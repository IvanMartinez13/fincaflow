use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::time::{Timestamp, civil::DateTime};
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Totals {
    organizations_total: i64,
    organizations_active: i64,
    organizations_inactive: i64,
    users_total: i64,
    users_active: i64,
    users_inactive: i64,
    superadmins: i64,
    active_superadmins: i64,
    invitations_pending: i64,
    invitations_accepted: i64,
    invitations_cancelled: i64,
    invitations_expired: i64,
}

#[derive(db::FromRow, Serialize)]
struct Registrations {
    date: String,
    organizations: i64,
    users: i64,
}

#[derive(db::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Activity {
    id: String,
    kind: String,
    title: String,
    href: String,
    at: Timestamp,
}

pub async fn show() -> laravel::Result<Page> {
    let now = laravel::now().datetime();
    let totals = totals(now).await?;
    let registrations = registrations(now).await?;
    let activity = activity(now).await?;

    Ok(inertia::render(
        "Admin/Dashboard",
        props! {
            organizations => totals.organizations_active,
            users => totals.users_active,
            superadmins => totals.active_superadmins,
            invitations => totals.invitations_pending,
            totals => totals,
            registrations => registrations,
            activity => activity,
        },
    ))
}

async fn totals(now: DateTime) -> laravel::Result<Totals> {
    db::query!(
        "SELECT * FROM (
            SELECT count(*) AS organizations_total,
                count(*) FILTER (WHERE status = 'active') AS organizations_active,
                count(*) FILTER (WHERE status = 'inactive') AS organizations_inactive
            FROM organizations
        ) organizations CROSS JOIN (
            SELECT count(*) AS users_total,
                count(*) FILTER (WHERE is_active) AS users_active, count(*) FILTER (WHERE NOT is_active) AS users_inactive,
                count(*) FILTER (WHERE is_superadmin) AS superadmins,
                count(*) FILTER (WHERE is_superadmin AND is_active) AS active_superadmins
            FROM users
        ) users CROSS JOIN (
            SELECT count(*) FILTER (WHERE accepted_at IS NULL AND cancelled_at IS NULL AND expires_at > {now}) AS invitations_pending,
                count(*) FILTER (WHERE accepted_at IS NOT NULL) AS invitations_accepted,
                count(*) FILTER (WHERE accepted_at IS NULL AND cancelled_at IS NOT NULL) AS invitations_cancelled,
                count(*) FILTER (WHERE accepted_at IS NULL AND cancelled_at IS NULL AND expires_at <= {now}) AS invitations_expired
            FROM invitations WHERE organization_id IS NULL
        ) invitations"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| laravel::Error::msg("No se pudieron calcular los indicadores globales."))
}

async fn registrations(now: DateTime) -> laravel::Result<Vec<Registrations>> {
    db::query!(
        "WITH months AS (
            SELECT date_trunc('month', timezone('Europe/Madrid', {now}::timestamp AT TIME ZONE 'UTC')) AS last_month
        ), events AS (
            SELECT date_trunc('month', timezone('Europe/Madrid', created_at AT TIME ZONE 'UTC')) AS month, 'organization' AS kind
            FROM organizations, months WHERE created_at BETWEEN
                timezone('UTC', timezone('Europe/Madrid', last_month - interval '11 months')) AND {now}
            UNION ALL
            SELECT date_trunc('month', timezone('Europe/Madrid', created_at AT TIME ZONE 'UTC')), 'user'
            FROM users, months WHERE created_at BETWEEN
                timezone('UTC', timezone('Europe/Madrid', last_month - interval '11 months')) AND {now}
        ), totals_by_month AS (
            SELECT month, count(*) FILTER (WHERE kind = 'organization') AS organizations,
                count(*) FILTER (WHERE kind = 'user') AS users
            FROM events GROUP BY month
        )
        SELECT point::date::text AS date, coalesce(t.organizations, 0) AS organizations,
            coalesce(t.users, 0) AS users
        FROM months CROSS JOIN LATERAL generate_series(last_month - interval '11 months', last_month, interval '1 month') point
        LEFT JOIN totals_by_month t ON t.month = point
        ORDER BY point"
    )
    .select_as()
    .await
}

async fn activity(now: DateTime) -> laravel::Result<Vec<Activity>> {
    db::query!(
        "SELECT * FROM (
            (SELECT 'organization-' || id AS id, 'organization_created' AS kind, name AS title,
                '/admin/organizations/' || id AS href, created_at AS at
             FROM organizations WHERE created_at <= {now} ORDER BY created_at DESC, id DESC LIMIT 8)
            UNION ALL
            (SELECT 'user-' || id, 'user_created', name, '/admin/users/' || id, created_at
             FROM users WHERE created_at <= {now} ORDER BY created_at DESC, id DESC LIMIT 8)
            UNION ALL
            (SELECT 'invitation-' || id, 'invitation_accepted', email, '/admin/invitations', accepted_at
             FROM invitations WHERE organization_id IS NULL AND accepted_at <= {now}
             ORDER BY accepted_at DESC, id DESC LIMIT 8)
        ) recent ORDER BY at DESC, id LIMIT 8"
    )
    .select_as()
    .await
}
