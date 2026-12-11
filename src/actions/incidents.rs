use laravel::db;
use laravel::mail::{self, Address};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::invalid;

use crate::mail::IncidentAssigned;
use crate::models::{
    Community, CommunityAssignment, Incident, IncidentActivity, IncidentActivityType, IncidentCategory,
    IncidentPriority, IncidentStatus, MembershipStatus, OrganizationMembership, User,
};

#[allow(clippy::too_many_arguments)]
pub async fn create_incident(
    actor: &User,
    membership: &OrganizationMembership,
    community: &Community,
    property_id: Option<u64>,
    title: &str,
    description: &str,
    category: IncidentCategory,
    priority: IncidentPriority,
    due_date: Option<laravel::time::civil::Date>,
    assigned_membership_id: Option<u64>,
) -> laravel::Result<u64> {
    db::transaction(async |tx| {
        let sequence = db::query!(tx, "SELECT nextval('incidents_reference_sequence')")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| laravel::Error::msg("No se pudo generar la referencia de la incidencia."))?;
        let reference = format!("INC-{sequence:08}");
        let incident = create!(Incident {
            organization_id: membership.organization_id,
            community_id: community.id,
            property_id,
            reference: &reference,
            title: title,
            description: description,
            category: category,
            priority: priority,
            status: IncidentStatus::Open,
            reported_by_user_id: actor.id,
            assigned_membership_id: assigned_membership_id,
            reported_at: laravel::now(),
            due_date: due_date,
            resolved_at: None::<Timestamp>,
            closed_at: None::<Timestamp>,
        })
        .await?;

        record(
            &incident,
            actor,
            membership,
            IncidentActivityType::Created,
            None,
            Some(format!(
                "{} · {}",
                priority_label(priority),
                status_label(IncidentStatus::Open)
            )),
            None,
        )
        .await?;

        if let Some(assignee_id) = assigned_membership_id {
            let assignee = authorized_assignee(membership.organization_id, community.id, assignee_id).await?;
            record(
                &incident,
                actor,
                membership,
                IncidentActivityType::AssignmentChanged,
                None,
                Some(assignee.user.name.clone()),
                None,
            )
            .await?;
            notify_assignee(&incident, community, &assignee).await?;
        }

        Ok(incident.id)
    })
    .await
}

#[allow(clippy::too_many_arguments)]
pub async fn update_details(
    incident_id: u64,
    membership: &OrganizationMembership,
    actor: &User,
    title: &str,
    description: &str,
    category: IncidentCategory,
    priority: IncidentPriority,
    due_date: Option<laravel::time::civil::Date>,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut incident = locked_incident(membership.organization_id, incident_id).await?;
        let previous_priority = incident.priority;
        update!(incident {
            title: title,
            description: description,
            category: category,
            priority: priority,
            due_date: due_date
        })
        .await?;

        if previous_priority != priority {
            record(
                &incident,
                actor,
                membership,
                IncidentActivityType::PriorityChanged,
                Some(priority_label(previous_priority).to_owned()),
                Some(priority_label(priority).to_owned()),
                None,
            )
            .await?;
        }
        Ok(())
    })
    .await
}

pub async fn change_status(
    incident_id: u64,
    membership: &OrganizationMembership,
    actor: &User,
    status: IncidentStatus,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let mut incident = locked_incident(membership.organization_id, incident_id).await?;
        let previous = incident.status;
        if previous == status {
            return Ok(());
        }
        let now: laravel::time::Timestamp = laravel::now().into();
        let (resolved_at, closed_at) = match status {
            IncidentStatus::Resolved => (Some(now), None),
            IncidentStatus::Closed => (Some(incident.resolved_at.unwrap_or(now)), Some(now)),
            IncidentStatus::Open | IncidentStatus::InProgress | IncidentStatus::Pending => (None, None),
        };
        update!(incident {
            status: status,
            resolved_at: resolved_at,
            closed_at: closed_at
        })
        .await?;
        record(
            &incident,
            actor,
            membership,
            IncidentActivityType::StatusChanged,
            Some(status_label(previous).to_owned()),
            Some(status_label(status).to_owned()),
            None,
        )
        .await?;
        Ok(())
    })
    .await
}

pub async fn assign(
    incident_id: u64,
    membership: &OrganizationMembership,
    actor: &User,
    assigned_membership_id: Option<u64>,
) -> laravel::Result<bool> {
    db::transaction(async |_| {
        let mut incident = locked_incident(membership.organization_id, incident_id).await?;
        if incident.assigned_membership_id == assigned_membership_id {
            return Ok(false);
        }

        let assignee = match assigned_membership_id {
            Some(id) => Some(authorized_assignee(membership.organization_id, incident.community_id, id).await?),
            None => None,
        };
        let previous = match incident.assigned_membership_id {
            Some(id) => OrganizationMembership::query()
                .filter(OrganizationMembership::id.eq(id))
                .filter(OrganizationMembership::organization_id.eq(membership.organization_id))
                .with(OrganizationMembership::user)
                .first()
                .await?
                .map(|member| member.user.name.clone()),
            None => None,
        };
        let current = assignee.as_ref().map(|member| member.user.name.clone());
        update!(incident {
            assigned_membership_id: assigned_membership_id
        })
        .await?;
        record(
            &incident,
            actor,
            membership,
            IncidentActivityType::AssignmentChanged,
            previous,
            current,
            None,
        )
        .await?;
        if let Some(assignee) = assignee {
            let community = Community::query()
                .filter(Community::id.eq(incident.community_id))
                .filter(Community::organization_id.eq(membership.organization_id))
                .first()
                .await?
                .or_abort(404)?;
            notify_assignee(&incident, &community, &assignee).await?;
        }
        Ok(true)
    })
    .await
}

pub async fn comment(
    incident: &Incident,
    actor: &User,
    membership: &OrganizationMembership,
    body: &str,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        let locked = locked_incident(membership.organization_id, incident.id).await?;
        record(
            &locked,
            actor,
            membership,
            IncidentActivityType::Comment,
            None,
            None,
            Some(body.trim().to_owned()),
        )
        .await
    })
    .await
}

async fn locked_incident(organization_id: u64, incident_id: u64) -> laravel::Result<Incident> {
    Incident::query()
        .filter(Incident::organization_id.eq(organization_id))
        .filter(Incident::id.eq(incident_id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn authorized_assignee(
    organization_id: u64,
    community_id: u64,
    membership_id: u64,
) -> laravel::Result<OrganizationMembership> {
    let member = OrganizationMembership::query()
        .filter(OrganizationMembership::id.eq(membership_id))
        .filter(OrganizationMembership::organization_id.eq(organization_id))
        .filter(OrganizationMembership::status.eq(MembershipStatus::Active))
        .has_where(OrganizationMembership::user, User::is_active.eq(true))
        .with(OrganizationMembership::user)
        .first()
        .await?
        .or_abort(404)?;
    if !CommunityAssignment::query()
        .filter(CommunityAssignment::organization_id.eq(organization_id))
        .filter(CommunityAssignment::community_id.eq(community_id))
        .filter(CommunityAssignment::organization_membership_id.eq(member.id))
        .exists()
        .await?
    {
        invalid!(assigned_membership_id => "Selecciona una persona activa asignada a esta comunidad.");
    }
    Ok(member)
}

async fn record(
    incident: &Incident,
    actor: &User,
    membership: &OrganizationMembership,
    activity_type: IncidentActivityType,
    old_value: Option<String>,
    new_value: Option<String>,
    body: Option<String>,
) -> laravel::Result<()> {
    create!(IncidentActivity {
        organization_id: incident.organization_id,
        community_id: incident.community_id,
        incident_id: incident.id,
        user_id: actor.id,
        organization_membership_id: membership.id,
        activity_type: activity_type,
        old_value: old_value,
        new_value: new_value,
        body: body,
    })
    .await?;
    Ok(())
}

async fn notify_assignee(
    incident: &Incident,
    community: &Community,
    assignee: &OrganizationMembership,
) -> laravel::Result<()> {
    let url = format!(
        "{}/incidents/{}",
        laravel::config().app.url.trim_end_matches('/'),
        incident.id
    );
    mail::to(Address::new(&assignee.user.email).with_name(&assignee.user.name))
        .queue(IncidentAssigned {
            reference: incident.reference.clone(),
            title: incident.title.clone(),
            description: incident.description.clone(),
            community: community.name.clone(),
            priority: priority_label(incident.priority).to_owned(),
            url,
            year: laravel::now().year(),
        })
        .await
}

pub fn status_label(status: IncidentStatus) -> &'static str {
    match status {
        IncidentStatus::Open => "Abierta",
        IncidentStatus::InProgress => "En curso",
        IncidentStatus::Pending => "Pendiente",
        IncidentStatus::Resolved => "Resuelta",
        IncidentStatus::Closed => "Cerrada",
    }
}

pub fn priority_label(priority: IncidentPriority) -> &'static str {
    match priority {
        IncidentPriority::Low => "Baja",
        IncidentPriority::Medium => "Media",
        IncidentPriority::High => "Alta",
        IncidentPriority::Urgent => "Urgente",
    }
}

pub fn category_label(category: IncidentCategory) -> &'static str {
    match category {
        IncidentCategory::Plumbing => "Fontanería",
        IncidentCategory::Electricity => "Electricidad",
        IncidentCategory::Elevator => "Ascensor",
        IncidentCategory::Maintenance => "Mantenimiento",
        IncidentCategory::Cleaning => "Limpieza",
        IncidentCategory::Security => "Seguridad",
        IncidentCategory::Coexistence => "Convivencia",
        IncidentCategory::Structural => "Estructural",
        IncidentCategory::Other => "Otros",
    }
}
