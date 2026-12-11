use crate::config::documents as document_config;
use crate::http::{active_organization, workspace::Workspace};
use crate::models::{
    Community, CommunityAssignment, Document, DocumentCategory, DocumentPolicy, DocumentStatus, Incident,
    MembershipRole, OrganizationMembership, Owner, Property, User,
};
use laravel::auth::Authenticated;
use laravel::db::Builder;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage::{self, FileResponse};
use laravel::time::civil::Date;
use laravel::validation::invalid;
use serde_json::json;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(100))]
    q: Option<String>,
    community_id: Option<u64>,
    property_id: Option<u64>,
    incident_id: Option<u64>,
    owner_id: Option<u64>,
    category: Option<DocumentCategory>,
    status: Option<DocumentStatus>,
    sort: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DocumentForm {
    community_id: Option<u64>,
    property_id: Option<u64>,
    incident_id: Option<u64>,
    owner_id: Option<u64>,
    #[validate(required, max_length(255))]
    title: String,
    description: Option<String>,
    category: DocumentCategory,
    document_date: Option<Date>,
    #[validate(required)]
    file: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct MetadataForm {
    #[validate(required, max_length(255))]
    title: String,
    description: Option<String>,
    category: DocumentCategory,
    document_date: Option<Date>,
}

async fn active(user: &User, session: &Session) -> laravel::Result<OrganizationMembership> {
    active_organization::resolve(user, session).await?.or_abort(404)
}

pub async fn visible(membership: &OrganizationMembership) -> laravel::Result<Builder<Document>> {
    let query = Document::query().filter(Document::organization_id.eq(membership.organization_id));
    if matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) {
        return Ok(query);
    }
    let community_ids: Vec<_> = crate::http::handlers::communities::accessible(membership)
        .get()
        .await?
        .into_iter()
        .map(|community| community.id)
        .collect();
    Ok(query
        .filter(Document::owner_id.is_null())
        .filter(Document::community_id.is_in(community_ids)))
}

async fn assigned_to(membership: &OrganizationMembership, community_id: Option<u64>) -> laravel::Result<bool> {
    let Some(community_id) = community_id else {
        return Ok(false);
    };
    CommunityAssignment::query()
        .filter(CommunityAssignment::organization_id.eq(membership.organization_id))
        .filter(CommunityAssignment::community_id.eq(community_id))
        .filter(CommunityAssignment::organization_membership_id.eq(membership.id))
        .exists()
        .await
}

async fn locate(
    user: &User,
    membership: &OrganizationMembership,
    id: u64,
    managing: bool,
) -> laravel::Result<(Document, bool)> {
    let document = visible(membership)
        .await?
        .filter(Document::id.eq(crate::http::handlers::supported_id(id)?))
        .with((
            Document::community,
            Document::property,
            Document::incident,
            Document::owner,
            Document::uploader,
        ))
        .first()
        .await?
        .or_abort(404)?;
    let assigned = assigned_to(membership, document.community_id).await?;
    if !user
        .can(DocumentPolicy::view, (&document, membership, &assigned))
        .await?
    {
        return Err(laravel::abort(404));
    }
    if managing && !can_manage(membership, assigned) {
        return Err(laravel::abort(403));
    }
    Ok((document, assigned))
}

fn can_manage(membership: &OrganizationMembership, assigned: bool) -> bool {
    matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin)
        || (membership.role == MembershipRole::Manager && assigned)
}

fn category_label(category: DocumentCategory) -> &'static str {
    match category {
        DocumentCategory::Minutes => "Actas",
        DocumentCategory::Contract => "Contratos",
        DocumentCategory::Invoice => "Facturas",
        DocumentCategory::Quotation => "Presupuestos",
        DocumentCategory::Insurance => "Seguros",
        DocumentCategory::Certificate => "Certificados",
        DocumentCategory::Maintenance => "Mantenimiento",
        DocumentCategory::Photograph => "Fotografías",
        DocumentCategory::Other => "Otros",
    }
}

fn status_label(status: DocumentStatus) -> &'static str {
    match status {
        DocumentStatus::Active => "Activo",
        DocumentStatus::Archived => "Archivado",
    }
}

fn previewable(mime_type: &str) -> bool {
    matches!(mime_type, "application/pdf" | "image/jpeg" | "image/png" | "image/webp")
}

fn document_json(document: &Document) -> serde_json::Value {
    json!({
        "id": document.id.to_string(),
        "title": document.title,
        "description": document.description,
        "category": document.category,
        "categoryLabel": category_label(document.category),
        "filename": document.original_filename,
        "mimeType": document.mime_type,
        "sizeBytes": document.size_bytes,
        "documentDate": document.document_date,
        "status": document.status,
        "statusLabel": status_label(document.status),
        "createdAt": document.created_at,
        "previewable": previewable(&document.mime_type),
    })
}

pub async fn index(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let visible_rows = visible(&membership).await?;
    let counts = json!({
        "total": visible(&membership).await?.count().await?,
        "active": visible(&membership).await?.filter(Document::status.eq(DocumentStatus::Active)).count().await?,
        "archived": visible(&membership).await?.filter(Document::status.eq(DocumentStatus::Archived)).count().await?,
    });
    let rows = visible_rows
        .filter(filters.q.as_deref().map(|q| {
            Document::title.contains(q) | Document::description.contains(q) | Document::original_filename.contains(q)
        }))
        .filter(filters.community_id.map(|id| Document::community_id.eq(id)))
        .filter(filters.property_id.map(|id| Document::property_id.eq(id)))
        .filter(filters.incident_id.map(|id| Document::incident_id.eq(id)))
        .filter(filters.owner_id.map(|id| Document::owner_id.eq(id)))
        .filter(filters.category.map(|category| Document::category.eq(category)))
        .filter(filters.status.map(|status| Document::status.eq(status)))
        .with((
            Document::community,
            Document::property,
            Document::incident,
            Document::owner,
        ))
        .order_by(match filters.sort.as_deref() {
            Some("oldest") => Document::created_at.asc(),
            Some("title") => Document::title.asc(),
            Some("date") => Document::document_date.desc(),
            _ => Document::created_at.desc(),
        })
        .order_by(Document::id.desc())
        .simple_paginate(25)
        .await?
        .with_query_string()
        .map(|document| {
            let mut item = document_json(&document);
            item["community"] = json!(document.community.as_ref().map(|community| community.name.clone()));
            item["property"] = json!(document.property.as_ref().map(|property| property.reference.clone()));
            item["incident"] = json!(document.incident.as_ref().map(|incident| incident.reference.clone()));
            item["owner"] = json!(document.owner.as_ref().map(owner_name));
            item
        });
    let workspace = Workspace::load(&user, Some(&membership)).await?;
    Ok(inertia::render(
        "Documents/Index",
        props! {
            documents => rows,
            counts => counts,
            filters => json!({"q":filters.q,"community_id":filters.community_id,"property_id":filters.property_id,"incident_id":filters.incident_id,"owner_id":filters.owner_id,"category":filters.category,"status":filters.status,"sort":filters.sort}),
            canCreate => matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin | MembershipRole::Manager),
            workspace => workspace,
        },
    ))
}

fn owner_name(owner: &Owner) -> String {
    if owner.owner_type == crate::models::OwnerType::Company {
        owner.company_name.clone().unwrap_or_default()
    } else {
        format!(
            "{} {}",
            owner.first_name.as_deref().unwrap_or(""),
            owner.last_name.as_deref().unwrap_or("")
        )
    }
}

pub async fn create(
    user: Authenticated<User>,
    session: Session,
    Query(filters): Query<Filters>,
) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let communities = crate::http::handlers::communities::accessible(&membership)
        .get()
        .await?;
    let properties = crate::http::handlers::properties::accessible(&membership)
        .await?
        .order_by(Property::reference)
        .get()
        .await?;
    let incidents = crate::http::handlers::incidents::accessible(&membership)
        .await?
        .order_by(Incident::reference)
        .get()
        .await?;
    let can_manage_all = matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin);
    let owners = if can_manage_all {
        Owner::query()
            .filter(Owner::organization_id.eq(membership.organization_id))
            .filter(Owner::status.eq(crate::models::OwnerStatus::Active))
            .order_by(Owner::id)
            .get()
            .await?
    } else {
        Vec::new()
    };
    let selected_incident = filters
        .incident_id
        .and_then(|id| incidents.iter().find(|incident| incident.id == id));
    if membership.role == MembershipRole::Employee {
        if selected_incident.is_none() || filters.owner_id.is_some() {
            return Err(laravel::abort(403));
        }
    } else if membership.role == MembershipRole::Manager
        && filters.community_id.is_none()
        && filters.property_id.is_none()
        && selected_incident.is_none()
        && filters.owner_id.is_none()
    {
        return Err(laravel::abort(403));
    }
    if filters.owner_id.is_some() && !can_manage_all {
        return Err(laravel::abort(403));
    }
    Ok(inertia::render(
        "Documents/Form",
        props! {
            document => None::<Document>,
            communities => communities.iter().map(|c|json!({"id":c.id.to_string(),"name":c.name})).collect::<Vec<_>>(),
            properties => properties.iter().map(|p|json!({"id":p.id.to_string(),"communityId":p.community_id.to_string(),"reference":p.reference})).collect::<Vec<_>>(),
            incidents => incidents.iter().map(|i|json!({"id":i.id.to_string(),"communityId":i.community_id.to_string(),"propertyId":i.property_id.map(|id|id.to_string()),"reference":i.reference,"title":i.title})).collect::<Vec<_>>(),
            owners => owners.iter().map(|o|json!({"id":o.id.to_string(),"name":owner_name(o)})).collect::<Vec<_>>(),
            selected => json!({"communityId":filters.community_id.map(|id|id.to_string()).or_else(||selected_incident.map(|i|i.community_id.to_string())),"propertyId":filters.property_id.map(|id|id.to_string()).or_else(||selected_incident.and_then(|i|i.property_id.map(|id|id.to_string()))),"incidentId":filters.incident_id.map(|id|id.to_string()),"ownerId":filters.owner_id.map(|id|id.to_string())}),
            canManageAll => can_manage_all,
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

async fn validate_upload(upload: &UploadedFile) -> laravel::Result<String> {
    if upload.size() == 0 || upload.size() > document_config::max_upload_bytes() {
        invalid!(file => "El archivo debe tener un tamaño superior a 0 y no superar el límite configurado.");
    }
    let ext = upload.client_extension().unwrap_or_default().to_ascii_lowercase();
    let detected_mime = upload.content_type().unwrap_or_default();
    let valid_mime = match ext.as_str() {
        "pdf" if detected_mime == "application/pdf" && upload.extension() == Some("pdf") => "application/pdf",
        "jpg" | "jpeg" if detected_mime == "image/jpeg" => "image/jpeg",
        "png" if detected_mime == "image/png" => "image/png",
        "webp" if detected_mime == "image/webp" => "image/webp",
        "docx" | "xlsx" if detected_mime == "application/zip" => {
            let bytes = upload.bytes().await.map_err(laravel::Error::from)?;
            let entries = zip_entry_names(&bytes).ok_or_else(|| laravel::abort(422))?;
            let has_content_types = entries.iter().any(|entry| *entry == "[Content_Types].xml");
            let has_macros = entries.iter().any(|entry| {
                let lower = entry.to_ascii_lowercase();
                lower.contains("vbaproject")
                    || lower.starts_with("word/embeddings/")
                    || lower.starts_with("xl/embeddings/")
            });
            if !has_content_types || has_macros {
                invalid!(file => "El documento Office no es válido o contiene macros/objetos incrustados no admitidos.");
            }
            let valid_package = if ext == "docx" {
                entries.iter().any(|entry| *entry == "word/document.xml")
            } else {
                entries.iter().any(|entry| *entry == "xl/workbook.xml")
            };
            if !valid_package {
                invalid!(file => "La extensión no corresponde al contenido del documento.");
            }
            if ext == "docx" {
                "application/vnd.openxmlformats-officedocument.wordprocessingml.document"
            } else {
                "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet"
            }
        }
        _ => invalid!(file => "Tipo de archivo no permitido. Usa PDF, JPG, PNG, WebP, DOCX o XLSX sin macros."),
    };
    Ok(valid_mime.to_owned())
}

fn zip_entry_names(bytes: &[u8]) -> Option<Vec<String>> {
    let lower_bound = bytes.len().saturating_sub(65_557);
    let eocd = (lower_bound..bytes.len().saturating_sub(3))
        .rev()
        .find(|offset| bytes.get(*offset..*offset + 4) == Some(b"PK\x05\x06"))?;
    let entries = read_u16(bytes, eocd + 10)? as usize;
    let central_size = read_u32(bytes, eocd + 12)? as usize;
    let central_offset = read_u32(bytes, eocd + 16)? as usize;
    if entries > 20_000 || central_offset.checked_add(central_size)? > bytes.len() {
        return None;
    }
    let mut cursor = central_offset;
    let mut names = Vec::with_capacity(entries);
    for _ in 0..entries {
        if bytes.get(cursor..cursor + 4)? != b"PK\x01\x02" {
            return None;
        }
        let name_len = read_u16(bytes, cursor + 28)? as usize;
        let extra_len = read_u16(bytes, cursor + 30)? as usize;
        let comment_len = read_u16(bytes, cursor + 32)? as usize;
        let name_start = cursor + 46;
        let name_end = name_start.checked_add(name_len)?;
        let name = std::str::from_utf8(bytes.get(name_start..name_end)?).ok()?;
        names.push(name.to_owned());
        cursor = name_end.checked_add(extra_len)?.checked_add(comment_len)?;
    }
    (cursor <= central_offset + central_size).then_some(names)
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(offset..offset + 2)?.try_into().ok()?))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(offset..offset + 4)?.try_into().ok()?))
}

fn safe_filename(filename: &str) -> laravel::Result<String> {
    let filename = filename
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or_default()
        .chars()
        .filter(|character| !character.is_control())
        .take(255)
        .collect::<String>();
    if filename.trim().is_empty() || filename == "." || filename == ".." {
        invalid!(file => "El nombre original del archivo no es válido.");
    }
    Ok(filename)
}

async fn resolve_relations(
    membership: &OrganizationMembership,
    community_id: Option<u64>,
    property_id: Option<u64>,
    incident_id: Option<u64>,
    owner_id: Option<u64>,
) -> laravel::Result<Option<u64>> {
    let mut resolved_community = None;
    if let Some(id) = property_id {
        let property = Property::query()
            .filter(Property::id.eq(crate::http::handlers::supported_id(id)?))
            .filter(Property::organization_id.eq(membership.organization_id))
            .first()
            .await?
            .or_abort(404)?;
        resolved_community = Some(property.community_id);
    }
    if let Some(id) = incident_id {
        let incident = Incident::query()
            .filter(Incident::id.eq(crate::http::handlers::supported_id(id)?))
            .filter(Incident::organization_id.eq(membership.organization_id))
            .first()
            .await?
            .or_abort(404)?;
        if resolved_community.is_some_and(|community| community != incident.community_id) {
            invalid!(incident_id => "El inmueble y la incidencia deben pertenecer a la misma comunidad.");
        }
        if property_id.is_some() && incident.property_id.is_some() && property_id != incident.property_id {
            invalid!(property_id => "El inmueble no coincide con el de la incidencia.");
        }
        resolved_community = Some(incident.community_id);
    }
    if let Some(id) = community_id {
        Community::query()
            .filter(Community::id.eq(crate::http::handlers::supported_id(id)?))
            .filter(Community::organization_id.eq(membership.organization_id))
            .first()
            .await?
            .or_abort(404)?;
        if resolved_community.is_some_and(|expected| expected != id) {
            invalid!(community_id => "La comunidad no coincide con el inmueble o incidencia seleccionados.");
        }
        resolved_community = Some(id);
    }
    if let Some(id) = owner_id {
        Owner::query()
            .filter(Owner::id.eq(crate::http::handlers::supported_id(id)?))
            .filter(Owner::organization_id.eq(membership.organization_id))
            .first()
            .await?
            .or_abort(404)?;
    }
    Ok(resolved_community)
}

async fn authorize_upload(
    membership: &OrganizationMembership,
    community_id: Option<u64>,
    incident_id: Option<u64>,
    owner_id: Option<u64>,
) -> laravel::Result<()> {
    if matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) {
        return Ok(());
    }
    if owner_id.is_some() || community_id.is_none() {
        return Err(laravel::abort(403));
    }
    let assigned = assigned_to(membership, community_id).await?;
    if !assigned {
        return Err(laravel::abort(404));
    }
    match membership.role {
        MembershipRole::Owner | MembershipRole::Admin | MembershipRole::Manager => Ok(()),
        MembershipRole::Employee if incident_id.is_some() && owner_id.is_none() => Ok(()),
        _ => Err(laravel::abort(403)),
    }
}

pub async fn store(
    user: Authenticated<User>,
    session: Session,
    Valid(form): Valid<DocumentForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    let filename = safe_filename(form.file.client_name())?;
    let mime_type = validate_upload(&form.file).await?;
    let community_id = resolve_relations(
        &membership,
        form.community_id,
        form.property_id,
        form.incident_id,
        form.owner_id,
    )
    .await?;
    authorize_upload(&membership, community_id, form.incident_id, form.owner_id).await?;
    let disk = storage::disk("local")?;
    let path = disk.put_file("documents", &form.file).await?;
    let result = laravel::db::transaction(async |_| {
        create!(Document {
            organization_id: membership.organization_id,
            community_id: community_id,
            property_id: form.property_id,
            incident_id: form.incident_id,
            owner_id: form.owner_id,
            uploaded_by_user_id: user.id,
            title: &form.title,
            description: &form.description,
            category: form.category,
            original_filename: &filename,
            storage_path: &path,
            disk: "local",
            mime_type: &mime_type,
            size_bytes: form.file.size(),
            document_date: form.document_date,
            status: DocumentStatus::Active,
        })
        .await
    })
    .await;
    match result {
        Ok(document) => Ok(redirect!(show, document.id).with("status", "Documento subido.")),
        Err(error) => {
            if let Err(cleanup_error) = disk.delete(&path).await {
                tracing::error!(document_path = %path, error = %cleanup_error, "No se pudo limpiar el archivo tras fallar su registro");
            }
            Err(error)
        }
    }
}

pub async fn show(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let (document, assigned) = locate(&user, &membership, id, false).await?;
    let can_manage = can_manage(&membership, assigned);
    let mut data = document_json(&document);
    data["communityId"] = json!(document.community_id.map(|id| id.to_string()));
    data["communityName"] = json!(document.community.as_ref().map(|community| community.name.clone()));
    data["propertyReference"] = json!(document.property.as_ref().map(|property| property.reference.clone()));
    data["incidentReference"] = json!(document.incident.as_ref().map(|incident| incident.reference.clone()));
    data["ownerName"] = json!(document.owner.as_ref().map(owner_name));
    data["uploader"] = json!(document.uploader.name);
    Ok(inertia::render(
        "Documents/Show",
        props! {
            document => data,
            canManage => can_manage,
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn edit(user: Authenticated<User>, session: Session, Params(id): Params<u64>) -> laravel::Result<Page> {
    let membership = active(&user, &session).await?;
    let (document, _assigned) = locate(&user, &membership, id, true).await?;
    Ok(inertia::render(
        "Documents/Form",
        props! {
            document => json!({"id":document.id.to_string(),"title":document.title,"description":document.description,"category":document.category,"documentDate":document.document_date,"filename":document.original_filename,"communityId":document.community_id.map(|id|id.to_string()),"propertyId":document.property_id.map(|id|id.to_string()),"incidentId":document.incident_id.map(|id|id.to_string()),"ownerId":document.owner_id.map(|id|id.to_string())}),
            communities => Vec::<serde_json::Value>::new(), properties => Vec::<serde_json::Value>::new(),
            incidents => Vec::<serde_json::Value>::new(), owners => Vec::<serde_json::Value>::new(),
            selected => serde_json::Value::Null,
            canManageAll => matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin),
            workspace => Workspace::load(&user, Some(&membership)).await?,
        },
    ))
}

pub async fn update(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
    Valid(form): Valid<MetadataForm>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    let (mut document, _) = locate(&user, &membership, id, true).await?;
    update!(document {
        title: &form.title,
        description: &form.description,
        category: form.category,
        document_date: form.document_date,
    })
    .await?;
    Ok(redirect!(show, id).with("status", "Documento actualizado."))
}

pub async fn download(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
) -> laravel::Result<FileResponse> {
    let membership = active(&user, &session).await?;
    let (document, _) = locate(&user, &membership, id, false).await?;
    Ok(storage::disk(&document.disk)?
        .download(&document.storage_path)?
        .name(document.original_filename)
        .content_type(document.mime_type))
}

pub async fn preview(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
) -> laravel::Result<FileResponse> {
    let membership = active(&user, &session).await?;
    let (document, _) = locate(&user, &membership, id, false).await?;
    if !previewable(&document.mime_type) {
        return Err(laravel::abort(404));
    }
    Ok(storage::disk(&document.disk)?
        .response(&document.storage_path)?
        .name(document.original_filename)
        .content_type(document.mime_type))
}

async fn update_status(
    user: &User,
    membership: &OrganizationMembership,
    id: u64,
    status: DocumentStatus,
) -> laravel::Result<()> {
    let (mut document, _) = locate(user, membership, id, true).await?;
    update!(document { status: status }).await?;
    Ok(())
}

pub async fn archive(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    update_status(&user, &membership, id, DocumentStatus::Archived).await?;
    Ok(redirect!(show, id).with("status", "Documento archivado."))
}

pub async fn restore(
    user: Authenticated<User>,
    session: Session,
    Params(id): Params<u64>,
) -> laravel::Result<Redirect> {
    let membership = active(&user, &session).await?;
    update_status(&user, &membership, id, DocumentStatus::Active).await?;
    Ok(redirect!(show, id).with("status", "Documento restaurado."))
}

pub async fn related_by_community(
    membership: &OrganizationMembership,
    community_id: u64,
) -> laravel::Result<Vec<serde_json::Value>> {
    related(membership, Document::community_id.eq(community_id)).await
}

pub async fn related_by_property(
    membership: &OrganizationMembership,
    property_id: u64,
) -> laravel::Result<Vec<serde_json::Value>> {
    related(membership, Document::property_id.eq(property_id)).await
}

pub async fn related_by_incident(
    membership: &OrganizationMembership,
    incident_id: u64,
) -> laravel::Result<Vec<serde_json::Value>> {
    related(membership, Document::incident_id.eq(incident_id)).await
}

pub async fn related_by_owner(
    membership: &OrganizationMembership,
    owner_id: u64,
) -> laravel::Result<Vec<serde_json::Value>> {
    if !matches!(membership.role, MembershipRole::Owner | MembershipRole::Admin) {
        return Ok(Vec::new());
    }
    related(membership, Document::owner_id.eq(owner_id)).await
}

async fn related(
    membership: &OrganizationMembership,
    filter: impl laravel::db::IntoCondition,
) -> laravel::Result<Vec<serde_json::Value>> {
    Ok(visible(membership)
        .await?
        .filter(filter)
        .order_by(Document::created_at.desc())
        .order_by(Document::id.desc())
        .limit(10)
        .get()
        .await?
        .iter()
        .map(document_json)
        .collect())
}
