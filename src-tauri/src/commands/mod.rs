pub mod advanced;

use crate::db::{DbState, with_conn, with_conn_mut};
use crate::models::*;
use crate::util::{new_id, now, opt_str};
use rusqlite::{Row, params};
use serde::Deserialize;
use tauri::State;

#[tauri::command]
pub fn app_info() -> serde_json::Value {
    serde_json::json!({
        "name": "Korvetlia Prospect",
        "version": "1.0.0",
        "offline": true
    })
}

#[tauri::command]
pub fn db_status(state: State<DbState>) -> Result<String, String> {
    with_conn(&state, |conn| {
        let v: String = conn
            .query_row(
                "SELECT value FROM schema_metadata WHERE key='schema_version'",
                [],
                |r| r.get(0),
            )
            .map_err(|e| e.to_string())?;
        Ok(v)
    })
}

#[tauri::command]
pub fn workspace_ensure(_state: State<DbState>) -> Result<String, String> {
    Ok("default".to_string())
}

// ---------- Contacts ----------

fn row_to_contact(row: &Row) -> rusqlite::Result<Contact> {
    Ok(Contact {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        full_name: row.get(2)?,
        preferred_name: row.get(3)?,
        cpf: row.get(4)?,
        job_title: row.get(5)?,
        company_id: row.get(6)?,
        origin: row.get(7)?,
        segment: row.get(8)?,
        status: row.get(9)?,
        interest_level: row.get(10)?,
        potential: row.get(11)?,
        notes: row.get(12)?,
        last_interaction_at: row.get(13)?,
        next_contact_at: row.get(14)?,
        created_at: row.get(15)?,
        updated_at: row.get(16)?,
        methods: vec![],
        tags: vec![],
    })
}

#[tauri::command]
pub fn contacts_list(
    state: State<DbState>,
    workspace_id: Option<String>,
    query: Option<String>,
) -> Result<Vec<Contact>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut contacts: Vec<Contact> = Vec::new();
        let sql = if query
            .as_ref()
            .map(|q| !q.trim().is_empty())
            .unwrap_or(false)
        {
            "SELECT id,workspace_id,full_name,preferred_name,cpf,job_title,company_id,origin,segment,status,interest_level,potential,notes,last_interaction_at,next_contact_at,created_at,updated_at FROM contacts WHERE workspace_id=?1 AND (full_name LIKE ?2 OR cpf LIKE ?2) ORDER BY full_name"
        } else {
            "SELECT id,workspace_id,full_name,preferred_name,cpf,job_title,company_id,origin,segment,status,interest_level,potential,notes,last_interaction_at,next_contact_at,created_at,updated_at FROM contacts WHERE workspace_id=?1 ORDER BY full_name"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let like = format!("%{}%", query.unwrap_or_default());
        let rows = if like == "%%" {
            stmt.query(params![ws]).map_err(|e| e.to_string())?
        } else {
            stmt.query(params![ws, like]).map_err(|e| e.to_string())?
        };
        // collect
        let mut rows = rows;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            let mut c = row_to_contact(r).map_err(|e| e.to_string())?;
            // methods
            let mut mstmt = conn.prepare("SELECT id,contact_id,kind,value,is_primary FROM contact_methods WHERE contact_id=?1").map_err(|e| e.to_string())?;
            let mrows = mstmt.query(params![c.id]).map_err(|e| e.to_string())?;
            // collect methods
            let mut mr = mrows;
            while let Some(mrrow) = mr.next().map_err(|e| e.to_string())? {
                c.methods.push(ContactMethod {
                    id: mrrow.get(0).map_err(|e| e.to_string())?,
                    contact_id: mrrow.get(1).map_err(|e| e.to_string())?,
                    kind: mrrow.get(2).map_err(|e| e.to_string())?,
                    value: mrrow.get(3).map_err(|e| e.to_string())?,
                    is_primary: mrrow.get::<_, i64>(4).map_err(|e| e.to_string())? == 1,
                });
            }
            contacts.push(c);
        }
        Ok(contacts)
    })
}

#[derive(Deserialize)]
pub struct ContactInput {
    pub full_name: String,
    pub preferred_name: Option<String>,
    pub cpf: Option<String>,
    pub job_title: Option<String>,
    pub company_id: Option<String>,
    pub origin: Option<String>,
    pub segment: Option<String>,
    pub status: Option<String>,
    pub interest_level: Option<String>,
    pub potential: Option<String>,
    pub notes: Option<String>,
    pub next_contact_at: Option<String>,
    pub methods: Option<Vec<ContactMethodInput>>,
    pub tags: Option<Vec<String>>,
}

#[derive(Deserialize)]
pub struct ContactMethodInput {
    pub kind: String,
    pub value: String,
    pub is_primary: Option<bool>,
}

#[tauri::command]
pub fn contacts_get(state: State<DbState>, id: String) -> Result<Option<Contact>, String> {
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,full_name,preferred_name,cpf,job_title,company_id,origin,segment,status,interest_level,potential,notes,last_interaction_at,next_contact_at,created_at,updated_at FROM contacts WHERE id=?1").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![id]).map_err(|e| e.to_string())?;
        if let Some(r) = rows.next().map_err(|e| e.to_string())? {
            let mut c = row_to_contact(r).map_err(|e| e.to_string())?;
            // methods
            let mut mstmt = conn.prepare("SELECT id,contact_id,kind,value,is_primary FROM contact_methods WHERE contact_id=?1").map_err(|e|e.to_string())?;
            let mut mr = mstmt.query(params![c.id]).map_err(|e| e.to_string())?;
            while let Some(mrrow) = mr.next().map_err(|e| e.to_string())? {
                c.methods.push(ContactMethod {
                    id: mrrow.get(0).map_err(|e| e.to_string())?,
                    contact_id: mrrow.get(1).map_err(|e| e.to_string())?,
                    kind: mrrow.get(2).map_err(|e| e.to_string())?,
                    value: mrrow.get(3).map_err(|e| e.to_string())?,
                    is_primary: mrrow.get::<_, i64>(4).map_err(|e| e.to_string())? == 1,
                });
            }
            Ok(Some(c))
        } else {
            Ok(None)
        }
    })
}

#[tauri::command]
pub fn contacts_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: ContactInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    let notes_for_search = input.notes.clone();
    let full_name_for_search = input.full_name.clone();
    with_conn_mut(&state, |conn| {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "INSERT INTO contacts (id,workspace_id,full_name,preferred_name,cpf,job_title,company_id,origin,segment,status,interest_level,potential,notes,next_contact_at,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
            params![id, ws, input.full_name, opt_str(input.preferred_name), opt_str(input.cpf), opt_str(input.job_title), opt_str(input.company_id), opt_str(input.origin), opt_str(input.segment), input.status.unwrap_or_else(|| "active".to_string()), opt_str(input.interest_level), opt_str(input.potential), opt_str(input.notes), opt_str(input.next_contact_at), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        if let Some(methods) = input.methods {
            for m in methods {
                tx.execute(
                    "INSERT INTO contact_methods (id,contact_id,kind,value,is_primary,created_at) VALUES (?1,?2,?3,?4,?5,?6)",
                    params![new_id(), id, m.kind, m.value, if m.is_primary.unwrap_or(false) {1} else {0}, nowv],
                ).map_err(|e| e.to_string())?;
            }
        }
        // tags
        if let Some(tags) = input.tags {
            for t in tags {
                // ensure tag exists
                let tag_id: Option<String> = tx
                    .query_row(
                        "SELECT id FROM tags WHERE workspace_id=?1 AND name=?2",
                        params![ws, t],
                        |r| r.get(0),
                    )
                    .ok();
                let tid = match tag_id {
                    Some(x) => x,
                    None => {
                        let nid = new_id();
                        tx.execute("INSERT INTO tags (id,workspace_id,name,created_at) VALUES (?1,?2,?3,?4)", params![nid, ws, t, nowv]).map_err(|e| e.to_string())?;
                        nid
                    }
                };
                tx.execute("INSERT OR IGNORE INTO entity_tags (tag_id,entity_type,entity_id) VALUES (?1,'contact',?2)", params![tid, id]).map_err(|e| e.to_string())?;
            }
        }
        // audit
        tx.execute(
            "INSERT INTO audit_events (id,workspace_id,entity_type,entity_id,action,actor,details,created_at) VALUES (?1,?2,'contact',?3,'create',NULL,NULL,?4)",
            params![new_id(), ws, id, nowv],
        ).map_err(|e| e.to_string())?;
        // search index
        tx.execute(
            "INSERT INTO search_index (entity_type,entity_id,title,content) VALUES ('contact',?1,?2,?3)",
            params![id, full_name_for_search, notes_for_search.unwrap_or_default()],
        ).map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn contacts_update(
    state: State<DbState>,
    id: String,
    input: ContactInput,
) -> Result<(), String> {
    let nowv = now();
    let fn_for_search = input.full_name.clone();
    let notes_for_search = input.notes.clone();
    with_conn_mut(&state, |conn| {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "UPDATE contacts SET full_name=?1,preferred_name=?2,cpf=?3,job_title=?4,company_id=?5,origin=?6,segment=?7,status=?8,interest_level=?9,potential=?10,notes=?11,next_contact_at=?12,updated_at=?13 WHERE id=?14",
            params![input.full_name, opt_str(input.preferred_name), opt_str(input.cpf), opt_str(input.job_title), opt_str(input.company_id), opt_str(input.origin), opt_str(input.segment), input.status.unwrap_or_else(|| "active".to_string()), opt_str(input.interest_level), opt_str(input.potential), opt_str(input.notes), opt_str(input.next_contact_at), nowv, id],
        ).map_err(|e| e.to_string())?;
        // replace methods
        tx.execute(
            "DELETE FROM contact_methods WHERE contact_id=?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        if let Some(methods) = input.methods {
            // need workspace; fetch
            let ws: String = tx
                .query_row(
                    "SELECT workspace_id FROM contacts WHERE id=?1",
                    params![id],
                    |r| r.get(0),
                )
                .map_err(|e| e.to_string())?;
            for m in methods {
                tx.execute(
                    "INSERT INTO contact_methods (id,contact_id,kind,value,is_primary,created_at) VALUES (?1,?2,?3,?4,?5,?6)",
                    params![new_id(), id, m.kind, m.value, if m.is_primary.unwrap_or(false) {1} else {0}, nowv],
                ).map_err(|e| e.to_string())?;
            }
            let _ = ws;
        }
        tx.execute(
            "DELETE FROM search_index WHERE entity_type='contact' AND entity_id=?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute("INSERT INTO search_index (entity_type,entity_id,title,content) VALUES ('contact',?1,?2,?3)", params![id, fn_for_search, notes_for_search.unwrap_or_default()]).map_err(|e|e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn contacts_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM contact_methods WHERE contact_id=?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM entity_tags WHERE entity_type='contact' AND entity_id=?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM search_index WHERE entity_type='contact' AND entity_id=?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
        tx.execute("DELETE FROM contacts WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn contacts_search(state: State<DbState>, query: String) -> Result<Vec<Contact>, String> {
    contacts_list(state, None, Some(query))
}

// ---------- Companies ----------

#[derive(Deserialize)]
pub struct CompanyInput {
    pub legal_name: String,
    pub trade_name: Option<String>,
    pub cnpj: Option<String>,
    pub state_registration: Option<String>,
    pub segment: Option<String>,
    pub size: Option<String>,
    pub sector: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub country: Option<String>,
    pub zip: Option<String>,
    pub website: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub status: Option<String>,
    pub notes: Option<String>,
}

fn row_to_company(row: &Row) -> rusqlite::Result<Company> {
    Ok(Company {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        legal_name: row.get(2)?,
        trade_name: row.get(3)?,
        cnpj: row.get(4)?,
        state_registration: row.get(5)?,
        segment: row.get(6)?,
        size: row.get(7)?,
        sector: row.get(8)?,
        address: row.get(9)?,
        city: row.get(10)?,
        state: row.get(11)?,
        country: row.get(12)?,
        zip: row.get(13)?,
        website: row.get(14)?,
        phone: row.get(15)?,
        email: row.get(16)?,
        owner: row.get(17)?,
        origin: row.get(18)?,
        status: row.get(19)?,
        notes: row.get(20)?,
        created_at: row.get(21)?,
        updated_at: row.get(22)?,
    })
}

#[tauri::command]
pub fn companies_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Company>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,legal_name,trade_name,cnpj,state_registration,segment,size,sector,address,city,state,country,zip,website,phone,email,owner,origin,status,notes,created_at,updated_at FROM companies WHERE workspace_id=?1 ORDER BY legal_name").map_err(|e|e.to_string())?;
        let rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let mut rows = rows;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(row_to_company(r).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn companies_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: CompanyInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO companies (id,workspace_id,legal_name,trade_name,cnpj,state_registration,segment,size,sector,address,city,state,country,zip,website,phone,email,owner,origin,status,notes,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23)",
            params![id, ws, input.legal_name, opt_str(input.trade_name), opt_str(input.cnpj), opt_str(input.state_registration), opt_str(input.segment), opt_str(input.size), opt_str(input.sector), opt_str(input.address), opt_str(input.city), opt_str(input.state), opt_str(input.country), opt_str(input.zip), opt_str(input.website), opt_str(input.phone), opt_str(input.email), opt_str(input.owner), opt_str(input.origin), input.status.unwrap_or_else(|| "active".to_string()), opt_str(input.notes), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn companies_update(
    state: State<DbState>,
    id: String,
    input: CompanyInput,
) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE companies SET legal_name=?1,trade_name=?2,cnpj=?3,state_registration=?4,segment=?5,size=?6,sector=?7,address=?8,city=?9,state=?10,country=?11,zip=?12,website=?13,phone=?14,email=?15,owner=?16,origin=?17,status=?18,notes=?19,updated_at=?20 WHERE id=?21",
            params![input.legal_name, opt_str(input.trade_name), opt_str(input.cnpj), opt_str(input.state_registration), opt_str(input.segment), opt_str(input.size), opt_str(input.sector), opt_str(input.address), opt_str(input.city), opt_str(input.state), opt_str(input.country), opt_str(input.zip), opt_str(input.website), opt_str(input.phone), opt_str(input.email), opt_str(input.owner), opt_str(input.origin), input.status.unwrap_or_else(|| "active".to_string()), opt_str(input.notes), nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn companies_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM companies WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Leads ----------

#[derive(Deserialize)]
pub struct LeadInput {
    pub title: String,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub origin: Option<String>,
    pub campaign: Option<String>,
    pub owner: Option<String>,
    pub status: Option<String>,
    pub temperature: Option<String>,
    pub estimated_value: Option<f64>,
    pub probability: Option<f64>,
    pub next_step: Option<String>,
    pub first_contact_at: Option<String>,
    pub last_contact_at: Option<String>,
    pub expected_conversion_at: Option<String>,
    pub disqualification_reason: Option<String>,
    pub notes: Option<String>,
}

fn row_to_lead(row: &Row) -> rusqlite::Result<Lead> {
    Ok(Lead {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        contact_id: row.get(2)?,
        company_id: row.get(3)?,
        title: row.get(4)?,
        origin: row.get(5)?,
        campaign: row.get(6)?,
        owner: row.get(7)?,
        status: row.get(8)?,
        temperature: row.get(9)?,
        estimated_value: row.get(10)?,
        probability: row.get(11)?,
        next_step: row.get(12)?,
        first_contact_at: row.get(13)?,
        last_contact_at: row.get(14)?,
        expected_conversion_at: row.get(15)?,
        disqualification_reason: row.get(16)?,
        notes: row.get(17)?,
        created_at: row.get(18)?,
        updated_at: row.get(19)?,
    })
}

#[tauri::command]
pub fn leads_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Lead>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,contact_id,company_id,title,origin,campaign,owner,status,temperature,estimated_value,probability,next_step,first_contact_at,last_contact_at,expected_conversion_at,disqualification_reason,notes,created_at,updated_at FROM leads WHERE workspace_id=?1 ORDER BY created_at DESC").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(row_to_lead(r).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn leads_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: LeadInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO leads (id,workspace_id,contact_id,company_id,title,origin,campaign,owner,status,temperature,estimated_value,probability,next_step,first_contact_at,last_contact_at,expected_conversion_at,disqualification_reason,notes,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20)",
            params![id, ws, opt_str(input.contact_id), opt_str(input.company_id), input.title, opt_str(input.origin), opt_str(input.campaign), opt_str(input.owner), input.status.unwrap_or_else(|| "new".to_string()), opt_str(input.temperature), input.estimated_value, input.probability, opt_str(input.next_step), opt_str(input.first_contact_at), opt_str(input.last_contact_at), opt_str(input.expected_conversion_at), opt_str(input.disqualification_reason), opt_str(input.notes), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn leads_update(state: State<DbState>, id: String, input: LeadInput) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE leads SET contact_id=?1,company_id=?2,title=?3,origin=?4,campaign=?5,owner=?6,status=?7,temperature=?8,estimated_value=?9,probability=?10,next_step=?11,first_contact_at=?12,last_contact_at=?13,expected_conversion_at=?14,disqualification_reason=?15,notes=?16,updated_at=?17 WHERE id=?18",
            params![opt_str(input.contact_id), opt_str(input.company_id), input.title, opt_str(input.origin), opt_str(input.campaign), opt_str(input.owner), input.status.unwrap_or_else(|| "new".to_string()), opt_str(input.temperature), input.estimated_value, input.probability, opt_str(input.next_step), opt_str(input.first_contact_at), opt_str(input.last_contact_at), opt_str(input.expected_conversion_at), opt_str(input.disqualification_reason), opt_str(input.notes), nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn leads_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM leads WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Pipelines ----------

#[derive(Deserialize)]
pub struct PipelineInput {
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Deserialize)]
pub struct StageInput {
    pub pipeline_id: String,
    pub name: String,
    pub sort_order: Option<i64>,
    pub color: Option<String>,
    pub probability: Option<f64>,
}

#[tauri::command]
pub fn pipelines_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Pipeline>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,name,description,color,is_active,created_at,updated_at FROM pipelines WHERE workspace_id=?1 ORDER BY name").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            let pid: String = r.get(0).map_err(|e| e.to_string())?;
            let p = Pipeline {
                id: pid.clone(),
                workspace_id: r.get(1).map_err(|e| e.to_string())?,
                name: r.get(2).map_err(|e| e.to_string())?,
                description: r.get(3).map_err(|e| e.to_string())?,
                color: r.get(4).map_err(|e| e.to_string())?,
                is_active: r.get::<_, i64>(5).map_err(|e| e.to_string())? == 1,
                created_at: r.get(6).map_err(|e| e.to_string())?,
                updated_at: r.get(7).map_err(|e| e.to_string())?,
                stages: vec![],
            };
            // stages
            let mut sstmt = conn.prepare("SELECT id,pipeline_id,name,sort_order,color,probability FROM pipeline_stages WHERE pipeline_id=?1 ORDER BY sort_order").map_err(|e|e.to_string())?;
            let mut srows = sstmt.query(params![pid]).map_err(|e| e.to_string())?;
            let mut stages = Vec::new();
            while let Some(sr) = srows.next().map_err(|e| e.to_string())? {
                stages.push(PipelineStage {
                    id: sr.get(0).map_err(|e| e.to_string())?,
                    pipeline_id: sr.get(1).map_err(|e| e.to_string())?,
                    name: sr.get(2).map_err(|e| e.to_string())?,
                    sort_order: sr.get(3).map_err(|e| e.to_string())?,
                    color: sr.get(4).map_err(|e| e.to_string())?,
                    probability: sr.get(5).map_err(|e| e.to_string())?,
                });
            }
            let mut p = p;
            p.stages = stages;
            out.push(p);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn pipelines_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: PipelineInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO pipelines (id,workspace_id,name,description,color,is_active,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![id, ws, input.name, opt_str(input.description), opt_str(input.color), if input.is_active.unwrap_or(true) {1} else {0}, nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn pipelines_update(
    state: State<DbState>,
    id: String,
    input: PipelineInput,
) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE pipelines SET name=?1,description=?2,color=?3,is_active=?4,updated_at=?5 WHERE id=?6",
            params![input.name, opt_str(input.description), opt_str(input.color), if input.is_active.unwrap_or(true) {1} else {0}, nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn pipelines_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM pipelines WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn stages_list(
    state: State<DbState>,
    pipeline_id: String,
) -> Result<Vec<PipelineStage>, String> {
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,pipeline_id,name,sort_order,color,probability FROM pipeline_stages WHERE pipeline_id=?1 ORDER BY sort_order").map_err(|e|e.to_string())?;
        let mut rows = stmt
            .query(params![pipeline_id])
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(PipelineStage {
                id: r.get(0).map_err(|e| e.to_string())?,
                pipeline_id: r.get(1).map_err(|e| e.to_string())?,
                name: r.get(2).map_err(|e| e.to_string())?,
                sort_order: r.get(3).map_err(|e| e.to_string())?,
                color: r.get(4).map_err(|e| e.to_string())?,
                probability: r.get(5).map_err(|e| e.to_string())?,
            });
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn stages_create(state: State<DbState>, input: StageInput) -> Result<String, String> {
    let id = new_id();
    with_conn_mut(&state, |conn| {
        let sort = input.sort_order.unwrap_or(0);
        conn.execute(
            "INSERT INTO pipeline_stages (id,pipeline_id,name,sort_order,color,probability) VALUES (?1,?2,?3,?4,?5,?6)",
            params![id, input.pipeline_id, input.name, sort, opt_str(input.color), input.probability.unwrap_or(0.0)],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

// ---------- Opportunities ----------

#[derive(Deserialize)]
pub struct OpportunityInput {
    pub title: String,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub pipeline_id: String,
    pub stage_id: String,
    pub estimated_value: Option<f64>,
    pub currency: Option<String>,
    pub probability: Option<f64>,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub expected_close_date: Option<String>,
    pub competitors: Option<String>,
    pub next_action: Option<String>,
    pub notes: Option<String>,
}

fn row_to_opportunity(row: &Row) -> rusqlite::Result<Opportunity> {
    Ok(Opportunity {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        title: row.get(2)?,
        contact_id: row.get(3)?,
        company_id: row.get(4)?,
        pipeline_id: row.get(5)?,
        stage_id: row.get(6)?,
        estimated_value: row.get(7)?,
        currency: row.get(8)?,
        probability: row.get(9)?,
        weighted_value: row.get(10)?,
        owner: row.get(11)?,
        origin: row.get(12)?,
        open_date: row.get(13)?,
        expected_close_date: row.get(14)?,
        close_date: row.get(15)?,
        status: row.get(16)?,
        competitors: row.get(17)?,
        next_action: row.get(18)?,
        loss_reason: row.get(19)?,
        notes: row.get(20)?,
        created_at: row.get(21)?,
        updated_at: row.get(22)?,
    })
}

#[tauri::command]
pub fn opportunities_list(
    state: State<DbState>,
    workspace_id: Option<String>,
    pipeline_id: Option<String>,
) -> Result<Vec<Opportunity>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let sql = if pipeline_id.is_some() {
            "SELECT id,workspace_id,title,contact_id,company_id,pipeline_id,stage_id,estimated_value,currency,probability,weighted_value,owner,origin,open_date,expected_close_date,close_date,status,competitors,next_action,loss_reason,notes,created_at,updated_at FROM opportunities WHERE workspace_id=?1 AND pipeline_id=?2 ORDER BY created_at DESC"
        } else {
            "SELECT id,workspace_id,title,contact_id,company_id,pipeline_id,stage_id,estimated_value,currency,probability,weighted_value,owner,origin,open_date,expected_close_date,close_date,status,competitors,next_action,loss_reason,notes,created_at,updated_at FROM opportunities WHERE workspace_id=?1 ORDER BY created_at DESC"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        let mut rows = if let Some(pid) = pipeline_id {
            stmt.query(params![ws, pid]).map_err(|e| e.to_string())?
        } else {
            stmt.query(params![ws]).map_err(|e| e.to_string())?
        };
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(row_to_opportunity(r).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn opportunities_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: OpportunityInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    let est = input.estimated_value.unwrap_or(0.0);
    let prob = input.probability.unwrap_or(0.0);
    let weighted = est * prob / 100.0;
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO opportunities (id,workspace_id,title,contact_id,company_id,pipeline_id,stage_id,estimated_value,currency,probability,weighted_value,owner,origin,open_date,expected_close_date,status,competitors,next_action,notes,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)",
            params![id, ws, input.title, opt_str(input.contact_id), opt_str(input.company_id), input.pipeline_id, input.stage_id, est, input.currency.unwrap_or_else(|| "BRL".to_string()), prob, weighted, opt_str(input.owner), opt_str(input.origin), nowv, opt_str(input.expected_close_date), "open", opt_str(input.competitors), opt_str(input.next_action), opt_str(input.notes), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn opportunities_update(
    state: State<DbState>,
    id: String,
    input: OpportunityInput,
) -> Result<(), String> {
    let nowv = now();
    let est = input.estimated_value.unwrap_or(0.0);
    let prob = input.probability.unwrap_or(0.0);
    let weighted = est * prob / 100.0;
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE opportunities SET title=?1,contact_id=?2,company_id=?3,pipeline_id=?4,stage_id=?5,estimated_value=?6,currency=?7,probability=?8,weighted_value=?9,owner=?10,origin=?11,expected_close_date=?12,competitors=?13,next_action=?14,notes=?15,updated_at=?16 WHERE id=?17",
            params![input.title, opt_str(input.contact_id), opt_str(input.company_id), input.pipeline_id, input.stage_id, est, input.currency.unwrap_or_else(|| "BRL".to_string()), prob, weighted, opt_str(input.owner), opt_str(input.origin), opt_str(input.expected_close_date), opt_str(input.competitors), opt_str(input.next_action), opt_str(input.notes), nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn opportunities_move(
    state: State<DbState>,
    id: String,
    stage_id: String,
    status: Option<String>,
) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        if let Some(st) = status {
            conn.execute(
                "UPDATE opportunities SET stage_id=?1,status=?2,updated_at=?3, close_date=CASE WHEN ?2 IN ('won','lost') THEN ?3 ELSE close_date END WHERE id=?4",
                params![stage_id, st, nowv, id],
            ).map_err(|e| e.to_string())?;
        } else {
            conn.execute(
                "UPDATE opportunities SET stage_id=?1,updated_at=?2 WHERE id=?3",
                params![stage_id, nowv, id],
            )
            .map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}

#[tauri::command]
pub fn opportunities_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM opportunities WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Activities ----------

#[derive(Deserialize)]
pub struct ActivityInput {
    pub r#type: String,
    pub title: String,
    pub description: Option<String>,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub lead_id: Option<String>,
    pub opportunity_id: Option<String>,
    pub owner: Option<String>,
    pub scheduled_at: Option<String>,
    pub duration_minutes: Option<i64>,
    pub result: Option<String>,
    pub status: Option<String>,
    pub next_action: Option<String>,
}

fn row_to_activity(row: &Row) -> rusqlite::Result<Activity> {
    Ok(Activity {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        r#type: row.get(2)?,
        title: row.get(3)?,
        description: row.get(4)?,
        contact_id: row.get(5)?,
        company_id: row.get(6)?,
        lead_id: row.get(7)?,
        opportunity_id: row.get(8)?,
        owner: row.get(9)?,
        scheduled_at: row.get(10)?,
        duration_minutes: row.get(11)?,
        result: row.get(12)?,
        status: row.get(13)?,
        next_action: row.get(14)?,
        created_at: row.get(15)?,
        updated_at: row.get(16)?,
    })
}

#[tauri::command]
pub fn activities_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Activity>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,type,title,description,contact_id,company_id,lead_id,opportunity_id,owner,scheduled_at,duration_minutes,result,status,next_action,created_at,updated_at FROM activities WHERE workspace_id=?1 ORDER BY created_at DESC").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(row_to_activity(r).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn activities_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: ActivityInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO activities (id,workspace_id,type,title,description,contact_id,company_id,lead_id,opportunity_id,owner,scheduled_at,duration_minutes,result,status,next_action,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
            params![id, ws, input.r#type, input.title, opt_str(input.description), opt_str(input.contact_id), opt_str(input.company_id), opt_str(input.lead_id), opt_str(input.opportunity_id), opt_str(input.owner), opt_str(input.scheduled_at), input.duration_minutes, opt_str(input.result), input.status.unwrap_or_else(|| "pending".to_string()), opt_str(input.next_action), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn activities_update(
    state: State<DbState>,
    id: String,
    input: ActivityInput,
) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE activities SET type=?1,title=?2,description=?3,contact_id=?4,company_id=?5,lead_id=?6,opportunity_id=?7,owner=?8,scheduled_at=?9,duration_minutes=?10,result=?11,status=?12,next_action=?13,updated_at=?14 WHERE id=?15",
            params![input.r#type, input.title, opt_str(input.description), opt_str(input.contact_id), opt_str(input.company_id), opt_str(input.lead_id), opt_str(input.opportunity_id), opt_str(input.owner), opt_str(input.scheduled_at), input.duration_minutes, opt_str(input.result), input.status.unwrap_or_else(|| "pending".to_string()), opt_str(input.next_action), nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn activities_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM activities WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Tasks ----------

#[derive(Deserialize)]
pub struct TaskInput {
    pub title: String,
    pub description: Option<String>,
    pub priority: Option<String>,
    pub due_at: Option<String>,
    pub status: Option<String>,
    pub recurrence: Option<String>,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub opportunity_id: Option<String>,
    pub owner: Option<String>,
}

fn row_to_task(row: &Row) -> rusqlite::Result<Task> {
    Ok(Task {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        title: row.get(2)?,
        description: row.get(3)?,
        priority: row.get(4)?,
        due_at: row.get(5)?,
        status: row.get(6)?,
        recurrence: row.get(7)?,
        contact_id: row.get(8)?,
        company_id: row.get(9)?,
        opportunity_id: row.get(10)?,
        owner: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

#[tauri::command]
pub fn tasks_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Task>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,title,description,priority,due_at,status,recurrence,contact_id,company_id,opportunity_id,owner,created_at,updated_at FROM tasks WHERE workspace_id=?1 ORDER BY created_at DESC").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(row_to_task(r).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn tasks_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: TaskInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO tasks (id,workspace_id,title,description,priority,due_at,status,recurrence,contact_id,company_id,opportunity_id,owner,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![id, ws, input.title, opt_str(input.description), input.priority.unwrap_or_else(|| "medium".to_string()), opt_str(input.due_at), input.status.unwrap_or_else(|| "pending".to_string()), opt_str(input.recurrence), opt_str(input.contact_id), opt_str(input.company_id), opt_str(input.opportunity_id), opt_str(input.owner), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn tasks_update(state: State<DbState>, id: String, input: TaskInput) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE tasks SET title=?1,description=?2,priority=?3,due_at=?4,status=?5,recurrence=?6,contact_id=?7,company_id=?8,opportunity_id=?9,owner=?10,updated_at=?11 WHERE id=?12",
            params![input.title, opt_str(input.description), input.priority.unwrap_or_else(|| "medium".to_string()), opt_str(input.due_at), input.status.unwrap_or_else(|| "pending".to_string()), opt_str(input.recurrence), opt_str(input.contact_id), opt_str(input.company_id), opt_str(input.opportunity_id), opt_str(input.owner), nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn tasks_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM tasks WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Tags ----------

#[derive(Deserialize)]
pub struct TagInput {
    pub name: String,
    pub color: Option<String>,
}

#[tauri::command]
pub fn tags_list(state: State<DbState>, workspace_id: Option<String>) -> Result<Vec<Tag>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,name,color,created_at FROM tags WHERE workspace_id=?1 ORDER BY name").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(Tag {
                id: r.get(0).map_err(|e| e.to_string())?,
                workspace_id: r.get(1).map_err(|e| e.to_string())?,
                name: r.get(2).map_err(|e| e.to_string())?,
                color: r.get(3).map_err(|e| e.to_string())?,
                created_at: r.get(4).map_err(|e| e.to_string())?,
            });
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn tags_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: TagInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO tags (id,workspace_id,name,color,created_at) VALUES (?1,?2,?3,?4,?5)",
            params![id, ws, input.name, opt_str(input.color), nowv],
        )
        .map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn tags_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM tags WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Products ----------

#[derive(Deserialize)]
pub struct ProductInput {
    pub name: String,
    pub code: Option<String>,
    pub sku: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub unit: Option<String>,
    pub price: Option<f64>,
    pub currency: Option<String>,
    pub is_active: Option<bool>,
    pub notes: Option<String>,
}

fn row_to_product(row: &Row) -> rusqlite::Result<Product> {
    Ok(Product {
        id: row.get(0)?,
        workspace_id: row.get(1)?,
        name: row.get(2)?,
        code: row.get(3)?,
        sku: row.get(4)?,
        description: row.get(5)?,
        category: row.get(6)?,
        unit: row.get(7)?,
        price: row.get(8)?,
        currency: row.get(9)?,
        is_active: row.get::<_, i64>(10)? == 1,
        notes: row.get(11)?,
        created_at: row.get(12)?,
        updated_at: row.get(13)?,
    })
}

#[tauri::command]
pub fn products_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Product>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,name,code,sku,description,category,unit,price,currency,is_active,notes,created_at,updated_at FROM products WHERE workspace_id=?1 ORDER BY name").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(row_to_product(r).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn products_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: ProductInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO products (id,workspace_id,name,code,sku,description,category,unit,price,currency,is_active,notes,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![id, ws, input.name, opt_str(input.code), opt_str(input.sku), opt_str(input.description), opt_str(input.category), opt_str(input.unit), input.price, input.currency.unwrap_or_else(|| "BRL".to_string()), if input.is_active.unwrap_or(true) {1} else {0}, opt_str(input.notes), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn products_update(
    state: State<DbState>,
    id: String,
    input: ProductInput,
) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE products SET name=?1,code=?2,sku=?3,description=?4,category=?5,unit=?6,price=?7,currency=?8,is_active=?9,notes=?10,updated_at=?11 WHERE id=?12",
            params![input.name, opt_str(input.code), opt_str(input.sku), opt_str(input.description), opt_str(input.category), opt_str(input.unit), input.price, input.currency.unwrap_or_else(|| "BRL".to_string()), if input.is_active.unwrap_or(true) {1} else {0}, opt_str(input.notes), nowv, id],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn products_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM products WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Proposals ----------

#[derive(Deserialize)]
pub struct ProposalInput {
    pub number: String,
    pub opportunity_id: Option<String>,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub issue_date: Option<String>,
    pub validity_date: Option<String>,
    pub status: Option<String>,
    pub currency: Option<String>,
    pub subtotal: Option<f64>,
    pub discount: Option<f64>,
    pub total: Option<f64>,
    pub terms: Option<String>,
    pub notes: Option<String>,
}

#[tauri::command]
pub fn proposals_list(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<Vec<Proposal>, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT id,workspace_id,number,opportunity_id,contact_id,company_id,issue_date,validity_date,status,currency,subtotal,discount,total,terms,notes,created_at,updated_at FROM proposals WHERE workspace_id=?1 ORDER BY created_at DESC").map_err(|e|e.to_string())?;
        let mut rows = stmt.query(params![ws]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(Proposal {
                id: r.get(0).map_err(|e| e.to_string())?,
                workspace_id: r.get(1).map_err(|e| e.to_string())?,
                number: r.get(2).map_err(|e| e.to_string())?,
                opportunity_id: r.get(3).map_err(|e| e.to_string())?,
                contact_id: r.get(4).map_err(|e| e.to_string())?,
                company_id: r.get(5).map_err(|e| e.to_string())?,
                issue_date: r.get(6).map_err(|e| e.to_string())?,
                validity_date: r.get(7).map_err(|e| e.to_string())?,
                status: r.get(8).map_err(|e| e.to_string())?,
                currency: r.get(9).map_err(|e| e.to_string())?,
                subtotal: r.get(10).map_err(|e| e.to_string())?,
                discount: r.get(11).map_err(|e| e.to_string())?,
                total: r.get(12).map_err(|e| e.to_string())?,
                terms: r.get(13).map_err(|e| e.to_string())?,
                notes: r.get(14).map_err(|e| e.to_string())?,
                created_at: r.get(15).map_err(|e| e.to_string())?,
                updated_at: r.get(16).map_err(|e| e.to_string())?,
            });
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn proposals_create(
    state: State<DbState>,
    workspace_id: Option<String>,
    input: ProposalInput,
) -> Result<String, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    let id = new_id();
    let nowv = now();
    let issue = input.issue_date.unwrap_or_else(now);
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO proposals (id,workspace_id,number,opportunity_id,contact_id,company_id,issue_date,validity_date,status,currency,subtotal,discount,total,terms,notes,created_at,updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17)",
            params![id, ws, input.number, opt_str(input.opportunity_id), opt_str(input.contact_id), opt_str(input.company_id), issue, opt_str(input.validity_date), input.status.unwrap_or_else(|| "draft".to_string()), input.currency.unwrap_or_else(|| "BRL".to_string()), input.subtotal.unwrap_or(0.0), input.discount.unwrap_or(0.0), input.total.unwrap_or(0.0), opt_str(input.terms), opt_str(input.notes), nowv, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

// ---------- Dashboard ----------

#[tauri::command]
pub fn dashboard_stats(
    state: State<DbState>,
    workspace_id: Option<String>,
) -> Result<DashboardStats, String> {
    let ws = workspace_id.unwrap_or_else(|| "default".to_string());
    with_conn(&state, |conn| {
        let contacts_total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM contacts WHERE workspace_id=?1",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let leads_total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM leads WHERE workspace_id=?1",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let leads_new: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM leads WHERE workspace_id=?1 AND status='new'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let leads_qualified: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM leads WHERE workspace_id=?1 AND status='qualified'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let customers_active: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM contacts WHERE workspace_id=?1 AND status='active'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let companies_total: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM companies WHERE workspace_id=?1",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let opportunities_open: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM opportunities WHERE workspace_id=?1 AND status='open'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let opportunities_won: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM opportunities WHERE workspace_id=?1 AND status='won'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let opportunities_lost: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM opportunities WHERE workspace_id=?1 AND status='lost'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let pipeline_value: f64 = conn.query_row("SELECT COALESCE(SUM(estimated_value),0) FROM opportunities WHERE workspace_id=?1 AND status='open'", params![ws], |r| r.get(0)).unwrap_or(0.0);
        let pipeline_weighted: f64 = conn.query_row("SELECT COALESCE(SUM(weighted_value),0) FROM opportunities WHERE workspace_id=?1 AND status='open'", params![ws], |r| r.get(0)).unwrap_or(0.0);
        let won_value: f64 = conn.query_row("SELECT COALESCE(SUM(estimated_value),0) FROM opportunities WHERE workspace_id=?1 AND status='won'", params![ws], |r| r.get(0)).unwrap_or(0.0);
        let total_closed = opportunities_won + opportunities_lost;
        let conversion_rate = if total_closed > 0 {
            opportunities_won as f64 / total_closed as f64 * 100.0
        } else {
            0.0
        };
        let nowv = now();
        let activities_pending: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM activities WHERE workspace_id=?1 AND status='pending'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let activities_overdue: i64 = conn.query_row("SELECT COUNT(*) FROM activities WHERE workspace_id=?1 AND status='pending' AND scheduled_at IS NOT NULL AND scheduled_at < ?2", params![ws, nowv], |r| r.get(0)).unwrap_or(0);
        let tasks_pending: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM tasks WHERE workspace_id=?1 AND status='pending'",
                params![ws],
                |r| r.get(0),
            )
            .unwrap_or(0);
        let tasks_overdue: i64 = conn.query_row("SELECT COUNT(*) FROM tasks WHERE workspace_id=?1 AND status='pending' AND due_at IS NOT NULL AND due_at < ?2", params![ws, nowv], |r| r.get(0)).unwrap_or(0);
        Ok(DashboardStats {
            contacts_total,
            leads_total,
            leads_new,
            leads_qualified,
            customers_active,
            companies_total,
            opportunities_open,
            opportunities_won,
            opportunities_lost,
            pipeline_value,
            pipeline_weighted,
            won_value,
            conversion_rate,
            activities_pending,
            activities_overdue,
            tasks_pending,
            tasks_overdue,
        })
    })
}

// ---------- Global search ----------

#[tauri::command]
pub fn global_search(state: State<DbState>, query: String) -> Result<Vec<SearchResult>, String> {
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT entity_type, entity_id, title, snippet(search_index, 3, '<b>', '</b>', '...', 12) FROM search_index WHERE search_index MATCH ?1 LIMIT 50").map_err(|e|e.to_string())?;
        let mut rows = stmt
            .query(params![format!("{}*", query)])
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(SearchResult {
                entity_type: r.get(0).map_err(|e| e.to_string())?,
                entity_id: r.get(1).map_err(|e| e.to_string())?,
                title: r.get(2).map_err(|e| e.to_string())?,
                snippet: r.get(3).map_err(|e| e.to_string())?,
            });
        }
        Ok(out)
    })
}

// ---------- Export CSV ----------

#[tauri::command]
pub fn export_csv(state: State<DbState>, entity: String, path: String) -> Result<(), String> {
    with_conn(&state, |conn| {
        let (sql, headers) = match entity.as_str() {
            "contacts" => (
                "SELECT id,full_name,preferred_name,cpf,job_title,company_id,origin,segment,status,notes,created_at FROM contacts",
                vec![
                    "id",
                    "full_name",
                    "preferred_name",
                    "cpf",
                    "job_title",
                    "company_id",
                    "origin",
                    "segment",
                    "status",
                    "notes",
                    "created_at",
                ],
            ),
            "companies" => (
                "SELECT id,legal_name,trade_name,cnpj,segment,city,state,status,created_at FROM companies",
                vec![
                    "id",
                    "legal_name",
                    "trade_name",
                    "cnpj",
                    "segment",
                    "city",
                    "state",
                    "status",
                    "created_at",
                ],
            ),
            "leads" => (
                "SELECT id,title,status,origin,estimated_value,probability,created_at FROM leads",
                vec![
                    "id",
                    "title",
                    "status",
                    "origin",
                    "estimated_value",
                    "probability",
                    "created_at",
                ],
            ),
            "opportunities" => (
                "SELECT id,title,status,estimated_value,probability,weighted_value,open_date,expected_close_date FROM opportunities",
                vec![
                    "id",
                    "title",
                    "status",
                    "estimated_value",
                    "probability",
                    "weighted_value",
                    "open_date",
                    "expected_close_date",
                ],
            ),
            "activities" => (
                "SELECT id,type,title,status,scheduled_at,created_at FROM activities",
                vec![
                    "id",
                    "type",
                    "title",
                    "status",
                    "scheduled_at",
                    "created_at",
                ],
            ),
            "tasks" => (
                "SELECT id,title,priority,status,due_at,created_at FROM tasks",
                vec!["id", "title", "priority", "status", "due_at", "created_at"],
            ),
            "products" => (
                "SELECT id,name,code,sku,price,currency,is_active FROM products",
                vec![
                    "id",
                    "name",
                    "code",
                    "sku",
                    "price",
                    "currency",
                    "is_active",
                ],
            ),
            _ => return Err("unknown entity".to_string()),
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let ncols = headers.len();
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        let mut wtr = csv::Writer::from_path(&path).map_err(|e| e.to_string())?;
        wtr.write_record(&headers).map_err(|e| e.to_string())?;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            let mut rec = Vec::with_capacity(ncols);
            for i in 0..ncols {
                let v: rusqlite::types::Value = r.get(i).map_err(|e| e.to_string())?;
                let s = match v {
                    rusqlite::types::Value::Null => String::new(),
                    rusqlite::types::Value::Integer(x) => x.to_string(),
                    rusqlite::types::Value::Real(x) => x.to_string(),
                    rusqlite::types::Value::Text(x) => x,
                    rusqlite::types::Value::Blob(_) => String::from("[blob]"),
                };
                rec.push(s);
            }
            wtr.write_record(&rec).map_err(|e| e.to_string())?;
        }
        wtr.flush().map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Import CSV ----------

#[tauri::command]
pub fn import_csv(state: State<DbState>, entity: String, path: String) -> Result<String, String> {
    // Simple import: reads CSV with header and inserts contacts/companies/leads based on entity
    let mut rdr = csv::Reader::from_path(&path).map_err(|e| e.to_string())?;
    let headers = rdr.headers().map_err(|e| e.to_string())?.clone();
    let mut count = 0;
    match entity.as_str() {
        "contacts" => {
            for rec in rdr.records() {
                let rec = rec.map_err(|e| e.to_string())?;
                let name_idx = headers.iter().position(|h| h == "full_name").unwrap_or(0);
                let name = rec.get(name_idx).unwrap_or("").to_string();
                if name.trim().is_empty() {
                    continue;
                }
                let id = new_id();
                let nowv = now();
                with_conn_mut(&state, |conn| {
                    conn.execute(
                        "INSERT INTO contacts (id,workspace_id,full_name,status,created_at,updated_at) VALUES (?1,'default',?2,'active',?3,?4)",
                        params![id, name, nowv, nowv],
                    ).map_err(|e|e.to_string())?;
                    Ok(())
                })?;
                count += 1;
            }
        }
        "companies" => {
            for rec in rdr.records() {
                let rec = rec.map_err(|e| e.to_string())?;
                let name_idx = headers.iter().position(|h| h == "legal_name").unwrap_or(0);
                let name = rec.get(name_idx).unwrap_or("").to_string();
                if name.trim().is_empty() {
                    continue;
                }
                let id = new_id();
                let nowv = now();
                with_conn_mut(&state, |conn| {
                    conn.execute(
                        "INSERT INTO companies (id,workspace_id,legal_name,status,created_at,updated_at) VALUES (?1,'default',?2,'active',?3,?4)",
                        params![id, name, nowv, nowv],
                    ).map_err(|e|e.to_string())?;
                    Ok(())
                })?;
                count += 1;
            }
        }
        _ => return Err("unsupported entity for import".to_string()),
    }
    Ok(format!("imported {} records", count))
}

// ---------- Backup ----------

#[tauri::command]
pub fn backup_create(state: State<DbState>, dest_dir: String) -> Result<String, String> {
    // Use SQLite backup API via VACUUM INTO
    let ts = now().replace(':', "-");
    let path = format!("{}/korvetlia-prospect-backup-{}.db", dest_dir, ts);
    with_conn(&state, |conn| {
        conn.execute(&format!("VACUUM INTO '{}'", path), [])
            .map_err(|e| e.to_string())?;
        Ok(())
    })?;
    Ok(path)
}

#[tauri::command]
pub fn backup_list(dest_dir: String) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dest_dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("korvetlia-prospect-backup-") && name.ends_with(".db") {
                out.push(e.path().to_string_lossy().to_string());
            }
        }
    }
    out.sort();
    Ok(out)
}

#[tauri::command]
pub fn backup_restore(
    state: State<DbState>,
    backup_path: String,
    db_path: String,
) -> Result<(), String> {
    // Replace current db file with backup copy (requires restart). We'll copy file.
    std::fs::copy(&backup_path, &db_path).map_err(|e| e.to_string())?;
    let _ = state;
    Ok(())
}

// ---------- Settings ----------

#[tauri::command]
pub fn settings_get(state: State<DbState>, key: String) -> Result<Option<String>, String> {
    with_conn(&state, |conn| {
        let v = conn
            .query_row(
                "SELECT value FROM app_settings WHERE key=?1",
                params![key],
                |r| r.get(0),
            )
            .ok();
        Ok(v)
    })
}

#[tauri::command]
pub fn settings_set(state: State<DbState>, key: String, value: String) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO app_settings (key,value,updated_at) VALUES (?1,?2,?3) ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
            params![key, value, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------- Additional exports (TSV, XLSX, ODS, JSON, PDF) ----------

pub(crate) fn gather_rows(
    conn: &rusqlite::Connection,
    entity: &str,
) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let (sql, headers) = match entity {
        "contacts" => (
            "SELECT id,full_name,preferred_name,cpf,job_title,company_id,origin,segment,status,notes,created_at FROM contacts",
            vec![
                "id",
                "full_name",
                "preferred_name",
                "cpf",
                "job_title",
                "company_id",
                "origin",
                "segment",
                "status",
                "notes",
                "created_at",
            ],
        ),
        "companies" => (
            "SELECT id,legal_name,trade_name,cnpj,segment,city,state,status,created_at FROM companies",
            vec![
                "id",
                "legal_name",
                "trade_name",
                "cnpj",
                "segment",
                "city",
                "state",
                "status",
                "created_at",
            ],
        ),
        "leads" => (
            "SELECT id,title,status,origin,estimated_value,probability,created_at FROM leads",
            vec![
                "id",
                "title",
                "status",
                "origin",
                "estimated_value",
                "probability",
                "created_at",
            ],
        ),
        "opportunities" => (
            "SELECT id,title,status,estimated_value,probability,weighted_value,open_date,expected_close_date FROM opportunities",
            vec![
                "id",
                "title",
                "status",
                "estimated_value",
                "probability",
                "weighted_value",
                "open_date",
                "expected_close_date",
            ],
        ),
        "activities" => (
            "SELECT id,type,title,status,scheduled_at,created_at FROM activities",
            vec![
                "id",
                "type",
                "title",
                "status",
                "scheduled_at",
                "created_at",
            ],
        ),
        "tasks" => (
            "SELECT id,title,priority,status,due_at,created_at FROM tasks",
            vec!["id", "title", "priority", "status", "due_at", "created_at"],
        ),
        "products" => (
            "SELECT id,name,code,sku,price,currency,is_active FROM products",
            vec![
                "id",
                "name",
                "code",
                "sku",
                "price",
                "currency",
                "is_active",
            ],
        ),
        _ => return Err("unknown entity".to_string()),
    };
    let headers: Vec<String> = headers.iter().map(|s| s.to_string()).collect();
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let ncols = headers.len();
    let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    while let Some(r) = rows.next().map_err(|e| e.to_string())? {
        let mut rec = Vec::with_capacity(ncols);
        for i in 0..ncols {
            let v: rusqlite::types::Value = r.get(i).map_err(|e| e.to_string())?;
            let s = match v {
                rusqlite::types::Value::Null => String::new(),
                rusqlite::types::Value::Integer(x) => x.to_string(),
                rusqlite::types::Value::Real(x) => x.to_string(),
                rusqlite::types::Value::Text(x) => x,
                rusqlite::types::Value::Blob(_) => String::from("[blob]"),
            };
            rec.push(s);
        }
        out.push(rec);
    }
    Ok((headers, out))
}

#[tauri::command]
pub fn export_tsv(state: State<DbState>, entity: String, path: String) -> Result<(), String> {
    with_conn(&state, |conn| {
        let (headers, rows) = gather_rows(conn, &entity)?;
        let mut f = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        use std::io::Write;
        writeln!(f, "{}", headers.join("\t")).map_err(|e| e.to_string())?;
        for r in rows {
            writeln!(f, "{}", r.join("\t")).map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}

#[tauri::command]
pub fn export_json(state: State<DbState>, entity: String, path: String) -> Result<(), String> {
    with_conn(&state, |conn| {
        let (headers, rows) = gather_rows(conn, &entity)?;
        let mut arr = Vec::new();
        for r in rows {
            let mut obj = serde_json::Map::new();
            for (i, h) in headers.iter().enumerate() {
                obj.insert(h.clone(), serde_json::Value::String(r[i].clone()));
            }
            arr.push(serde_json::Value::Object(obj));
        }
        let json = serde_json::to_string_pretty(&arr).map_err(|e| e.to_string())?;
        std::fs::write(&path, json).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn export_xlsx(state: State<DbState>, entity: String, path: String) -> Result<(), String> {
    with_conn(&state, |conn| {
        let (headers, rows) = gather_rows(conn, &entity)?;
        let mut workbook = rust_xlsxwriter::Workbook::new();
        let worksheet = workbook.add_worksheet();
        for (i, h) in headers.iter().enumerate() {
            worksheet
                .write_string(0, i as u16, h)
                .map_err(|e| e.to_string())?;
        }
        for (ri, r) in rows.iter().enumerate() {
            for (ci, c) in r.iter().enumerate() {
                worksheet
                    .write_string((ri + 1) as u32, ci as u16, c)
                    .map_err(|e| e.to_string())?;
            }
        }
        workbook.save(&path).map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn export_ods(state: State<DbState>, entity: String, path: String) -> Result<(), String> {
    with_conn(&state, |conn| {
        let (headers, rows) = gather_rows(conn, &entity)?;
        // Build minimal ODS (OpenDocument Spreadsheet) as zip
        use std::io::Write;
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        // mimetype first, stored
        zip.start_file("mimetype", opts)
            .map_err(|e| e.to_string())?;
        zip.write_all(b"application/vnd.oasis.opendocument.spreadsheet")
            .map_err(|e| e.to_string())?;
        // content.xml
        let mut content = String::from(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\"><office:body><office:spreadsheet><table:table table:name=\"Sheet1\">",
        );
        // header row
        content.push_str("<table:table-row>");
        for h in &headers {
            content.push_str(&format!("<table:table-cell office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>", h));
        }
        content.push_str("</table:table-row>");
        for r in &rows {
            content.push_str("<table:table-row>");
            for c in r {
                content.push_str(&format!("<table:table-cell office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>", c));
            }
            content.push_str("</table:table-row>");
        }
        content.push_str(
            "</table:table></office:spreadsheet></office:body></office:document-content>",
        );
        let opts2 = zip::write::SimpleFileOptions::default();
        zip.start_file("content.xml", opts2)
            .map_err(|e| e.to_string())?;
        zip.write_all(content.as_bytes())
            .map_err(|e| e.to_string())?;
        // manifest
        let manifest = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\"><manifest:file-entry manifest:media-type=\"application/vnd.oasis.opendocument.spreadsheet\" manifest:full-path=\"/\"/><manifest:file-entry manifest:media-type=\"text/xml\" manifest:full-path=\"content.xml\"/></manifest:manifest>";
        zip.add_directory("META-INF", opts)
            .map_err(|e| e.to_string())?;
        zip.start_file("META-INF/manifest.xml", opts2)
            .map_err(|e| e.to_string())?;
        zip.write_all(manifest.as_bytes())
            .map_err(|e| e.to_string())?;
        zip.finish().map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn export_pdf(state: State<DbState>, entity: String, path: String) -> Result<(), String> {
    with_conn(&state, |conn| {
        let (headers, rows) = gather_rows(conn, &entity)?;
        use printpdf::*;
        let (doc, page1, layer1) =
            PdfDocument::new("Korvetlia Prospect", Mm(210.0), Mm(297.0), "Layer 1");
        let font = doc
            .add_builtin_font(BuiltinFont::Helvetica)
            .map_err(|e| e.to_string())?;
        let layer = doc.get_page(page1).get_layer(layer1);
        let mut y = 280.0;
        layer.use_text(
            format!("Relatório: {}", entity),
            14.0,
            Mm(10.0),
            Mm(y),
            &font,
        );
        y -= 8.0;
        layer.use_text(headers.join(" | "), 9.0, Mm(10.0), Mm(y), &font);
        y -= 6.0;
        for r in rows.iter().take(60) {
            layer.use_text(r.join(" | "), 8.0, Mm(10.0), Mm(y), &font);
            y -= 5.0;
            if y < 20.0 {
                break;
            }
        }
        doc.save(&mut std::io::BufWriter::new(
            std::fs::File::create(&path).map_err(|e| e.to_string())?,
        ))
        .map_err(|e| e.to_string())?;
        Ok(())
    })
}
