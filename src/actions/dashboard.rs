use std::collections::BTreeMap;

use laravel::db;
use serde::{Deserialize, Serialize};

use crate::models::{IncidentStatus, OrganizationMembership};

#[derive(Clone, Copy, Default, Serialize)]
pub enum Period {
    #[serde(rename = "7")]
    Week,
    #[default]
    #[serde(rename = "30")]
    Month,
    #[serde(rename = "90")]
    Quarter,
    #[serde(rename = "year")]
    Year,
}

impl Period {
    pub fn parse(value: Option<&str>) -> laravel::Result<Self> {
        match value {
            Some("7") => Ok(Self::Week),
            Some("30") | None => Ok(Self::Month),
            Some("90") => Ok(Self::Quarter),
            Some("year") => Ok(Self::Year),
            _ => Err(laravel::abort(422)),
        }
    }

    fn days(self) -> i32 {
        match self {
            Self::Week => 7,
            Self::Month => 30,
            Self::Quarter => 90,
            Self::Year => 0,
        }
    }

    fn bucket(self) -> &'static str {
        match self {
            Self::Week | Self::Month => "day",
            Self::Quarter => "week",
            Self::Year => "month",
        }
    }
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Overview {
    pub community_count: i64,
    pub active_communities: i64,
    pub property_count: i64,
    pub owner_count: i64,
    pub document_count: i64,
    pub incident_count: i64,
    pub open_incidents: i64,
    statuses: BTreeMap<String, i64>,
    priorities: BTreeMap<String, i64>,
    property_types: BTreeMap<String, i64>,
    document_categories: BTreeMap<String, i64>,
    period: PeriodStats,
    evolution: Vec<IncidentPoint>,
    attention: Attention,
    community_attention: Vec<CommunityAttention>,
    activity: Vec<Activity>,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct PeriodStats {
    reported: i64,
    resolved: i64,
    previous_reported: i64,
    previous_resolved: i64,
}

#[derive(Deserialize, Serialize)]
struct IncidentPoint {
    date: String,
    reported: i64,
    resolved: i64,
}

#[derive(Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Attention {
    urgent: i64,
    overdue: i64,
    unassigned: i64,
    mine: i64,
    incomplete_ownership: i64,
    latest_incident: Option<String>,
}

#[derive(Deserialize, Serialize)]
struct CommunityAttention {
    id: String,
    name: String,
    open: i64,
    urgent: i64,
    overdue: i64,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct Activity {
    id: String,
    kind: String,
    resource_id: String,
    title: String,
    detail: Option<String>,
    actor: Option<String>,
    community: Option<String>,
    at: String,
}

pub async fn overview(
    membership: &OrganizationMembership,
    community_ids: &[u64],
    community_id: Option<u64>,
    organization_wide: bool,
    period: Period,
) -> laravel::Result<Overview> {
    let ids = serde_json::json!(community_ids);
    let organization_id = membership.organization_id;
    let membership_id = membership.id;
    let days = period.days();
    let bucket = period.bucket();
    let now = laravel::now().datetime();
    let today = laravel::time::today();
    let resolved = super::incidents::status_label(IncidentStatus::Resolved);
    let closed = super::incidents::status_label(IncidentStatus::Closed);

    let result = db::query!(
        "WITH local_clock AS (
            SELECT timezone('Europe/Madrid', {now}::timestamp AT TIME ZONE 'UTC')::date AS today
        ), days AS (
            SELECT today, CASE WHEN {days} = 0 THEN date_trunc('year', today::timestamp)::date
                               ELSE today - ({days} - 1) END AS first_day
            FROM local_clock
        ), bounds AS (
            SELECT today, first_day,
                timezone('UTC', first_day::timestamp AT TIME ZONE 'Europe/Madrid') AS starts_at,
                timezone('UTC', (first_day - (today - first_day + 1))::timestamp AT TIME ZONE 'Europe/Madrid') AS previous_at
            FROM days
        ), communities_in_scope AS (
            SELECT c.id, c.name, c.status
            FROM communities c JOIN jsonb_array_elements_text({ids}::jsonb) permitted(id) ON c.id = permitted.id::bigint
            WHERE c.organization_id = {organization_id}
              AND ({community_id}::bigint IS NULL OR c.id = {community_id})
        ), scoped_properties AS (
            SELECT p.id, p.community_id, p.status, p.property_type, p.reference, p.name
            FROM properties p JOIN communities_in_scope c ON c.id = p.community_id
            WHERE p.organization_id = {organization_id}
        ), scoped_ownerships AS (
            SELECT o.id, o.property_id, o.owner_id, o.start_date, o.end_date, o.ownership_percentage, o.created_at
            FROM property_ownerships o JOIN scoped_properties p ON p.id = o.property_id
            WHERE o.organization_id = {organization_id}
        ), scoped_documents AS (
            SELECT d.id, d.community_id, d.category, d.title, d.created_at, d.uploaded_by_user_id
            FROM documents d LEFT JOIN communities_in_scope c ON c.id = d.community_id
            WHERE d.organization_id = {organization_id}
              AND (({organization_wide} AND {community_id}::bigint IS NULL)
                   OR (c.id IS NOT NULL AND ({organization_wide} OR d.owner_id IS NULL)))
        ), scoped_incidents AS (
            SELECT i.id, i.community_id, i.status, i.priority, i.assigned_membership_id, i.due_date,
                i.reported_at, i.resolved_at, i.created_at, i.reported_by_user_id, i.title, i.reference,
                i.status IN ('open', 'in_progress', 'pending') AS pending
            FROM incidents i JOIN communities_in_scope c ON c.id = i.community_id
            WHERE i.organization_id = {organization_id}
        ), incidence_rollup AS (
            SELECT count(*) AS total,
                count(*) FILTER (WHERE pending) AS open,
                count(*) FILTER (WHERE pending AND priority = 'urgent') AS urgent,
                count(*) FILTER (WHERE pending AND due_date < b.today) AS overdue,
                count(*) FILTER (WHERE pending AND assigned_membership_id IS NULL) AS unassigned,
                count(*) FILTER (WHERE pending AND assigned_membership_id = {membership_id}) AS mine
            FROM scoped_incidents CROSS JOIN bounds b
        ), incomplete_properties AS (
            SELECT p.id FROM scoped_properties p
            LEFT JOIN scoped_ownerships o ON o.property_id = p.id AND o.start_date <= {today}
                AND (o.end_date IS NULL OR o.end_date > {today})
            WHERE p.status = 'active'
            GROUP BY p.id HAVING coalesce(sum(o.ownership_percentage), 0) < 100
        ), community_risk AS (
            SELECT c.id::text, c.name, count(*) FILTER (WHERE i.pending) AS open,
                count(*) FILTER (WHERE i.pending AND i.priority = 'urgent') AS urgent,
                count(*) FILTER (WHERE i.pending AND i.due_date < b.today) AS overdue
            FROM scoped_incidents i JOIN communities_in_scope c ON c.id = i.community_id CROSS JOIN bounds b
            GROUP BY c.id, c.name
            HAVING count(*) FILTER (WHERE i.pending AND (i.priority = 'urgent' OR i.due_date < b.today)) > 0
            ORDER BY overdue DESC, urgent DESC, open DESC, c.id
            LIMIT 5
        ), resolutions AS (
            SELECT a.incident_id, a.created_at AS at
            FROM incident_activities a JOIN scoped_incidents i ON i.id = a.incident_id
                AND i.community_id = a.community_id
            WHERE a.organization_id = {organization_id} AND a.activity_type = 'status_changed'
              AND a.new_value IN ({resolved}, {closed})
              AND (a.old_value IS NULL OR a.old_value NOT IN ({resolved}, {closed}))
        ), incident_events AS (
            SELECT i.reported_at AS at, 'reported' AS kind FROM scoped_incidents i
            UNION ALL
            SELECT at, 'resolved' FROM resolutions
            UNION ALL
            SELECT i.resolved_at, 'resolved' FROM scoped_incidents i
            WHERE i.resolved_at IS NOT NULL AND NOT EXISTS (SELECT 1 FROM resolutions r WHERE r.incident_id = i.id)
        ), period_events AS (
            SELECT e.at, e.kind, date_trunc({bucket}::text, timezone('Europe/Madrid', e.at AT TIME ZONE 'UTC')) AS bucket_start
            FROM incident_events e CROSS JOIN bounds b
            WHERE e.at >= b.previous_at AND e.at <= {now}
        ), period_totals AS (
            SELECT count(*) FILTER (WHERE kind = 'reported' AND at >= b.starts_at) AS reported,
                count(*) FILTER (WHERE kind = 'resolved' AND at >= b.starts_at) AS resolved,
                count(*) FILTER (WHERE kind = 'reported' AND at < b.starts_at) AS previous_reported,
                count(*) FILTER (WHERE kind = 'resolved' AND at < b.starts_at) AS previous_resolved
            FROM period_events CROSS JOIN bounds b
        ), bucket_totals AS (
            SELECT bucket_start, count(*) FILTER (WHERE kind = 'reported') AS reported,
                count(*) FILTER (WHERE kind = 'resolved') AS resolved
            FROM period_events CROSS JOIN bounds b WHERE at >= b.starts_at GROUP BY bucket_start
        ), evolution AS (
            SELECT greatest(point::date, b.first_day)::text AS date,
                coalesce(t.reported, 0) AS reported, coalesce(t.resolved, 0) AS resolved
            FROM bounds b
            CROSS JOIN LATERAL generate_series(date_trunc({bucket}::text, b.first_day::timestamp),
                date_trunc({bucket}::text, b.today::timestamp), ('1 ' || {bucket}::text)::interval) point
            LEFT JOIN bucket_totals t ON t.bucket_start = point
        ), recent_activity AS (
            SELECT 'incident-' || a.id AS id,
                'incident_' || a.activity_type AS kind, i.id::text AS resource_id,
                i.reference || ' · ' || i.title AS title,
                CASE WHEN a.activity_type = 'comment' THEN left(a.body, 160)
                     ELSE nullif(concat_ws(' → ', a.old_value, a.new_value), '') END AS detail,
                u.name AS actor, c.name AS community, a.created_at AS at
            FROM incident_activities a JOIN scoped_incidents i ON i.id = a.incident_id
                AND i.community_id = a.community_id
            JOIN communities_in_scope c ON c.id = i.community_id JOIN users u ON u.id = a.user_id
            CROSS JOIN bounds b
            WHERE a.organization_id = {organization_id} AND a.created_at BETWEEN b.starts_at AND {now}
            UNION ALL
            SELECT 'incident-created-' || i.id, 'incident_created', i.id::text, i.reference || ' · ' || i.title,
                NULL, u.name, c.name, i.created_at
            FROM scoped_incidents i JOIN users u ON u.id = i.reported_by_user_id
            JOIN communities_in_scope c ON c.id = i.community_id CROSS JOIN bounds b
            WHERE i.created_at BETWEEN b.starts_at AND {now}
              AND NOT EXISTS (SELECT 1 FROM incident_activities a WHERE a.incident_id = i.id
                  AND a.organization_id = {organization_id} AND a.activity_type = 'created')
            UNION ALL
            SELECT 'document-' || d.id, 'document_added', d.id::text, d.title, NULL, u.name, c.name, d.created_at
            FROM scoped_documents d JOIN users u ON u.id = d.uploaded_by_user_id
            LEFT JOIN communities_in_scope c ON c.id = d.community_id CROSS JOIN bounds b
            WHERE d.created_at BETWEEN b.starts_at AND {now}
            UNION ALL
            SELECT 'ownership-added-' || o.id, 'ownership_added', p.id::text, coalesce(p.name, p.reference),
                replace(trim_scale(o.ownership_percentage)::text, '.', ',') || ' %', NULL, c.name, o.created_at
            FROM scoped_ownerships o JOIN scoped_properties p ON p.id = o.property_id
            JOIN communities_in_scope c ON c.id = p.community_id CROSS JOIN bounds b
            WHERE o.created_at BETWEEN b.starts_at AND {now}
            UNION ALL
            SELECT 'ownership-ended-' || o.id, 'ownership_ended', p.id::text, coalesce(p.name, p.reference),
                NULL, NULL, c.name, o.end_date::timestamp
            FROM scoped_ownerships o JOIN scoped_properties p ON p.id = o.property_id
            JOIN communities_in_scope c ON c.id = p.community_id CROSS JOIN bounds b
            WHERE o.end_date::timestamp BETWEEN b.starts_at AND {now}
        ), latest_activity AS (
            SELECT * FROM recent_activity ORDER BY at DESC, id LIMIT 10
        )
        SELECT jsonb_build_object(
            'communityCount', (SELECT count(*) FROM communities_in_scope),
            'activeCommunities', (SELECT count(*) FROM communities_in_scope WHERE status = 'active'),
            'propertyCount', (SELECT count(*) FROM scoped_properties),
            'ownerCount', CASE WHEN {organization_wide} AND {community_id}::bigint IS NULL
                THEN (SELECT count(*) FROM owners WHERE organization_id = {organization_id})
                ELSE (SELECT count(DISTINCT owner_id) FROM scoped_ownerships) END,
            'documentCount', (SELECT count(*) FROM scoped_documents),
            'incidentCount', r.total, 'openIncidents', r.open,
            'statuses', coalesce((SELECT jsonb_object_agg(status, total) FROM
                (SELECT status, count(*) AS total FROM scoped_incidents GROUP BY status) s), '{{}}'::jsonb),
            'priorities', coalesce((SELECT jsonb_object_agg(priority, total) FROM
                (SELECT priority, count(*) AS total FROM scoped_incidents GROUP BY priority) s), '{{}}'::jsonb),
            'propertyTypes', coalesce((SELECT jsonb_object_agg(property_type, total) FROM
                (SELECT property_type, count(*) AS total FROM scoped_properties GROUP BY property_type) s), '{{}}'::jsonb),
            'documentCategories', coalesce((SELECT jsonb_object_agg(category, total) FROM
                (SELECT category, count(*) AS total FROM scoped_documents GROUP BY category) s), '{{}}'::jsonb),
            'period', (SELECT jsonb_build_object('reported', reported, 'resolved', resolved,
                'previousReported', previous_reported, 'previousResolved', previous_resolved) FROM period_totals),
            'evolution', (SELECT jsonb_agg(to_jsonb(e) ORDER BY date) FROM evolution e),
            'attention', jsonb_build_object('urgent', r.urgent, 'overdue', r.overdue, 'unassigned', r.unassigned,
                'mine', r.mine, 'incompleteOwnership', (SELECT count(*) FROM incomplete_properties),
                'latestIncident', (SELECT id::text FROM scoped_incidents ORDER BY reported_at DESC, id DESC LIMIT 1)),
            'communityAttention', coalesce((SELECT jsonb_agg(to_jsonb(c) ORDER BY overdue DESC, urgent DESC, open DESC, id) FROM community_risk c), '[]'::jsonb),
            'activity', coalesce((SELECT jsonb_agg(jsonb_build_object('id', id, 'kind', kind, 'resourceId', resource_id,
                'title', title, 'detail', detail, 'actor', actor, 'community', community,
                'at', to_char(at, 'YYYY-MM-DD\"T\"HH24:MI:SS.US\"Z\"')) ORDER BY at DESC, id)
                FROM latest_activity), '[]'::jsonb)
        ) FROM incidence_rollup r"
    )
    .scalar::<serde_json::Value>()
    .await?
    .ok_or_else(|| laravel::Error::msg("No se pudo calcular el panel de la organización."))?;

    serde_json::from_value(result).map_err(|error| laravel::Error::msg(error.to_string()))
}
