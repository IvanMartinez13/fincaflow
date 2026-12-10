use laravel::db;
use laravel::model::{create, update};
use laravel::numeric::Decimal;
use laravel::prelude::*;
use laravel::time::civil::Date;
use laravel::validation::invalid;

use crate::models::{Owner, OwnerStatus, Property, PropertyOwnership};

#[derive(Clone)]
pub struct Values {
    pub owner_id: u64,
    pub ownership_percentage: Decimal,
    pub start_date: Date,
    pub end_date: Option<Date>,
    pub is_primary_contact: bool,
    pub notes: Option<String>,
}

pub async fn store(organization_id: u64, property_id: u64, values: Values) -> laravel::Result<PropertyOwnership> {
    db::transaction(async |_| {
        lock_property(organization_id, property_id).await?;
        validate_owner(organization_id, values.owner_id, false).await?;
        validate_period(property_id, None, &values).await?;
        if values.is_primary_contact {
            validate_primary_period(values.end_date)?;
            clear_primary_conflicts(property_id, None, values.start_date, values.end_date).await?;
        }
        create!(PropertyOwnership {
            organization_id,
            property_id,
            owner_id: values.owner_id,
            ownership_percentage: values.ownership_percentage,
            start_date: values.start_date,
            end_date: values.end_date,
            is_primary_contact: values.is_primary_contact,
            notes: &values.notes
        })
        .await
    })
    .await
}

pub async fn update(organization_id: u64, property_id: u64, ownership_id: u64, values: Values) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_property(organization_id, property_id).await?;
        let mut ownership = find_ownership(organization_id, property_id, ownership_id).await?;
        validate_owner(organization_id, values.owner_id, values.owner_id == ownership.owner_id).await?;
        validate_period(property_id, Some(ownership_id), &values).await?;
        if values.is_primary_contact {
            validate_primary_period(values.end_date)?;
            clear_primary_conflicts(property_id, Some(ownership_id), values.start_date, values.end_date).await?;
        }
        update!(ownership {
            owner_id: values.owner_id,
            ownership_percentage: values.ownership_percentage,
            start_date: values.start_date,
            end_date: values.end_date,
            is_primary_contact: values.is_primary_contact,
            notes: &values.notes
        })
        .await?;
        Ok(())
    })
    .await
}

pub async fn finish(organization_id: u64, property_id: u64, ownership_id: u64, end_date: Date) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_property(organization_id, property_id).await?;
        let mut ownership = find_ownership(organization_id, property_id, ownership_id).await?;
        if end_date <= ownership.start_date {
            invalid!(end_date => "La fecha de finalización debe ser posterior al inicio de la titularidad.");
        }
        if ownership.end_date.is_some_and(|existing| existing <= end_date) {
            invalid!(end_date => "La fecha indicada debe ser anterior a la finalización ya registrada.");
        }
        update!(ownership { end_date }).await?;
        Ok(())
    })
    .await
}

pub async fn set_primary(
    organization_id: u64,
    property_id: u64,
    ownership_id: u64,
    is_primary_contact: bool,
) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_property(organization_id, property_id).await?;
        let mut ownership = find_ownership(organization_id, property_id, ownership_id).await?;
        if is_primary_contact {
            validate_primary_period(ownership.end_date)?;
            clear_primary_conflicts(
                property_id,
                Some(ownership_id),
                ownership.start_date,
                ownership.end_date,
            )
            .await?;
        }
        update!(ownership { is_primary_contact }).await?;
        Ok(())
    })
    .await
}

pub async fn replace_current(organization_id: u64, property_id: u64, values: Values) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_property(organization_id, property_id).await?;
        let current = PropertyOwnership::query()
            .filter(PropertyOwnership::organization_id.eq(organization_id))
            .filter(PropertyOwnership::property_id.eq(property_id))
            .filter(PropertyOwnership::start_date.le(values.start_date))
            .filter(PropertyOwnership::end_date.is_null() | PropertyOwnership::end_date.gt(values.start_date))
            .get()
            .await?;
        for mut previous in current {
            if previous.start_date == values.start_date {
                invalid!(start_date => "El cambio debe comenzar después del inicio de las titularidades actuales.");
            }
            update!(previous {
                end_date: Some(values.start_date)
            })
            .await?;
        }
        validate_owner(organization_id, values.owner_id, false).await?;
        validate_period(property_id, None, &values).await?;
        if values.is_primary_contact {
            validate_primary_period(values.end_date)?;
            clear_primary_conflicts(property_id, None, values.start_date, values.end_date).await?;
        }
        create!(PropertyOwnership {
            organization_id,
            property_id,
            owner_id: values.owner_id,
            ownership_percentage: values.ownership_percentage,
            start_date: values.start_date,
            end_date: values.end_date,
            is_primary_contact: values.is_primary_contact,
            notes: &values.notes
        })
        .await?;
        Ok(())
    })
    .await
}

async fn lock_property(organization_id: u64, property_id: u64) -> laravel::Result<Property> {
    Property::query()
        .filter(Property::organization_id.eq(organization_id))
        .filter(Property::id.eq(property_id))
        .lock_for_update()
        .first()
        .await?
        .or_abort(404)
}

async fn find_ownership(
    organization_id: u64,
    property_id: u64,
    ownership_id: u64,
) -> laravel::Result<PropertyOwnership> {
    PropertyOwnership::query()
        .filter(PropertyOwnership::organization_id.eq(organization_id))
        .filter(PropertyOwnership::property_id.eq(property_id))
        .filter(PropertyOwnership::id.eq(ownership_id))
        .first()
        .await?
        .or_abort(404)
}

async fn validate_owner(organization_id: u64, owner_id: u64, allow_existing_inactive: bool) -> laravel::Result<()> {
    let owner = Owner::query()
        .filter(Owner::organization_id.eq(organization_id))
        .filter(Owner::id.eq(owner_id))
        .first()
        .await?
        .or_abort(404)?;
    if owner.status != OwnerStatus::Active && !allow_existing_inactive {
        return Err(laravel::abort(404));
    }
    Ok(())
}

async fn validate_period(property_id: u64, excluding_id: Option<u64>, values: &Values) -> laravel::Result<()> {
    if values.ownership_percentage <= Decimal::from(0) || values.ownership_percentage > Decimal::from(100) {
        invalid!(ownership_percentage => "El porcentaje debe ser superior a 0 e inferior o igual a 100.");
    }
    if values.end_date.is_some_and(|end| end <= values.start_date) {
        invalid!(end_date => "La fecha de finalización debe ser posterior al inicio.");
    }

    let rows = PropertyOwnership::query()
        .filter(PropertyOwnership::property_id.eq(property_id))
        .get()
        .await?
        .into_iter()
        .filter(|row| Some(row.id) != excluding_id)
        .collect::<Vec<_>>();

    if rows.iter().any(|row| {
        row.owner_id == values.owner_id && overlaps(row.start_date, row.end_date, values.start_date, values.end_date)
    }) {
        invalid!(owner_id => "El propietario ya tiene una titularidad en ese periodo.");
    }

    let mut checkpoints = vec![values.start_date];
    for row in &rows {
        for date in [Some(row.start_date), row.end_date].into_iter().flatten() {
            if date >= values.start_date && values.end_date.is_none_or(|end| date < end) {
                checkpoints.push(date);
            }
        }
    }
    checkpoints.sort();
    checkpoints.dedup();
    for date in checkpoints {
        let mut total = values.ownership_percentage.clone();
        for row in &rows {
            if row.start_date <= date && row.end_date.is_none_or(|end| date < end) {
                total += &row.ownership_percentage;
            }
        }
        if total > Decimal::from(100) {
            invalid!(ownership_percentage => "Las titularidades vigentes superarían el 100 % en alguna fecha.");
        }
    }

    Ok(())
}

fn overlaps(a_start: Date, a_end: Option<Date>, b_start: Date, b_end: Option<Date>) -> bool {
    a_end.is_none_or(|end| b_start < end) && b_end.is_none_or(|end| a_start < end)
}

fn validate_primary_period(end_date: Option<Date>) -> laravel::Result<()> {
    if end_date.is_some_and(|end| end <= laravel::time::today()) {
        invalid!(is_primary_contact => "Solo una titularidad vigente o futura puede ser contacto principal.");
    }
    Ok(())
}

async fn clear_primary_conflicts(
    property_id: u64,
    excluding_id: Option<u64>,
    start_date: Date,
    end_date: Option<Date>,
) -> laravel::Result<()> {
    let rows = PropertyOwnership::query()
        .filter(PropertyOwnership::property_id.eq(property_id))
        .filter(PropertyOwnership::is_primary_contact.eq(true))
        .get()
        .await?;
    for mut row in rows
        .into_iter()
        .filter(|row| Some(row.id) != excluding_id && overlaps(row.start_date, row.end_date, start_date, end_date))
    {
        update!(row {
            is_primary_contact: false
        })
        .await?;
    }
    Ok(())
}
