use crate::db::{DbState, with_conn, with_conn_mut};
use crate::util::{new_id, now};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::State;

// ---------------- Default pipeline seeding ----------------

#[tauri::command]
pub fn pipeline_ensure_default(state: State<DbState>) -> Result<String, String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        // Return existing pipeline if any
        let existing: Option<String> = conn
            .query_row(
                "SELECT id FROM pipelines WHERE workspace_id='default' ORDER BY created_at LIMIT 1",
                [],
                |r| r.get(0),
            )
            .ok();
        if let Some(id) = existing {
            return Ok(id);
        }
        let pid = new_id();
        conn.execute(
            "INSERT INTO pipelines (id,workspace_id,name,description,color,is_active,created_at,updated_at) VALUES (?1,'default','Funil Comercial','Pipeline padrão de vendas','#0866FF',1,?2,?2)",
            params![pid, nowv],
        ).map_err(|e| e.to_string())?;
        let stages = [
            ("Prospecção", 10.0),
            ("Primeiro contato", 15.0),
            ("Qualificação", 25.0),
            ("Necessidade identificada", 35.0),
            ("Apresentação comercial", 45.0),
            ("Proposta enviada", 60.0),
            ("Negociação", 75.0),
            ("Fechamento", 90.0),
            ("Ganho", 100.0),
            ("Perdido", 0.0),
        ];
        for (i, (name, prob)) in stages.iter().enumerate() {
            conn.execute(
                "INSERT INTO pipeline_stages (id,pipeline_id,name,sort_order,color,probability) VALUES (?1,?2,?3,?4,'#25D9FF',?5)",
                params![new_id(), pid, name, i as i64, prob],
            ).map_err(|e| e.to_string())?;
        }
        Ok(pid)
    })
}

#[tauri::command]
pub fn stages_update(
    state: State<DbState>,
    id: String,
    name: String,
    sort_order: i64,
    probability: f64,
) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute(
            "UPDATE pipeline_stages SET name=?1, sort_order=?2, probability=?3 WHERE id=?4",
            params![name, sort_order, probability, id],
        )
        .map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn stages_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM pipeline_stages WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------------- Duplicates ----------------

#[tauri::command]
pub fn contacts_duplicates(state: State<DbState>) -> Result<Vec<serde_json::Value>, String> {
    with_conn(&state, |conn| {
        let mut out = Vec::new();
        // By CPF
        let mut stmt = conn.prepare("SELECT cpf, GROUP_CONCAT(id), GROUP_CONCAT(full_name) FROM contacts WHERE cpf IS NOT NULL AND cpf <> '' GROUP BY cpf HAVING COUNT(*) > 1").map_err(|e| e.to_string())?;
        let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "criterion": "cpf",
                "value": r.get::<_, String>(0).unwrap_or_default(),
                "ids": r.get::<_, String>(1).unwrap_or_default(),
                "names": r.get::<_, String>(2).unwrap_or_default(),
            }));
        }
        // By email (contact_methods kind=email)
        let mut stmt2 = conn.prepare("SELECT cm.value, GROUP_CONCAT(DISTINCT c.id), GROUP_CONCAT(DISTINCT c.full_name) FROM contact_methods cm JOIN contacts c ON c.id=cm.contact_id WHERE cm.kind='email' GROUP BY cm.value HAVING COUNT(DISTINCT c.id) > 1").map_err(|e| e.to_string())?;
        let mut rows2 = stmt2.query([]).map_err(|e| e.to_string())?;
        while let Some(r) = rows2.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "criterion": "email",
                "value": r.get::<_, String>(0).unwrap_or_default(),
                "ids": r.get::<_, String>(1).unwrap_or_default(),
                "names": r.get::<_, String>(2).unwrap_or_default(),
            }));
        }
        // By phone
        let mut stmt3 = conn.prepare("SELECT cm.value, GROUP_CONCAT(DISTINCT c.id), GROUP_CONCAT(DISTINCT c.full_name) FROM contact_methods cm JOIN contacts c ON c.id=cm.contact_id WHERE cm.kind IN ('phone','whatsapp') GROUP BY cm.value HAVING COUNT(DISTINCT c.id) > 1").map_err(|e| e.to_string())?;
        let mut rows3 = stmt3.query([]).map_err(|e| e.to_string())?;
        while let Some(r) = rows3.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "criterion": "phone",
                "value": r.get::<_, String>(0).unwrap_or_default(),
                "ids": r.get::<_, String>(1).unwrap_or_default(),
                "names": r.get::<_, String>(2).unwrap_or_default(),
            }));
        }
        Ok(out)
    })
}

// ---------------- Custom fields ----------------

#[tauri::command]
pub fn custom_fields_list(
    state: State<DbState>,
    entity_type: Option<String>,
) -> Result<Vec<serde_json::Value>, String> {
    let nowv = now();
    let _ = nowv;
    with_conn(&state, |conn| {
        let mut out = Vec::new();
        let sql = if entity_type.is_some() {
            "SELECT id,workspace_id,entity_type,name,field_type,options,required,created_at FROM custom_fields WHERE entity_type=?1 ORDER BY name"
        } else {
            "SELECT id,workspace_id,entity_type,name,field_type,options,required,created_at FROM custom_fields ORDER BY entity_type, name"
        };
        let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
        let mut rows = if let Some(et) = entity_type {
            stmt.query(params![et]).map_err(|e| e.to_string())?
        } else {
            stmt.query([]).map_err(|e| e.to_string())?
        };
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "id": r.get::<_, String>(0).unwrap_or_default(),
                "workspace_id": r.get::<_, String>(1).unwrap_or_default(),
                "entity_type": r.get::<_, String>(2).unwrap_or_default(),
                "name": r.get::<_, String>(3).unwrap_or_default(),
                "field_type": r.get::<_, String>(4).unwrap_or_default(),
                "options": r.get::<_, Option<String>>(5).unwrap_or(None),
                "required": r.get::<_, i64>(6).unwrap_or(0) == 1,
                "created_at": r.get::<_, String>(7).unwrap_or_default(),
            }));
        }
        Ok(out)
    })
}

#[derive(Deserialize)]
pub struct CustomFieldInput {
    pub entity_type: String,
    pub name: String,
    pub field_type: String,
    pub options: Option<String>,
    pub required: Option<bool>,
}

#[tauri::command]
pub fn custom_fields_create(
    state: State<DbState>,
    input: CustomFieldInput,
) -> Result<String, String> {
    let id = new_id();
    let nowv = now();
    with_conn_mut(&state, |conn| {
        conn.execute(
            "INSERT INTO custom_fields (id,workspace_id,entity_type,name,field_type,options,required,created_at) VALUES (?1,'default',?2,?3,?4,?5,?6,?7)",
            params![id, input.entity_type, input.name, input.field_type, input.options, if input.required.unwrap_or(false) { 1 } else { 0 }, nowv],
        ).map_err(|e| e.to_string())?;
        Ok(id)
    })
}

#[tauri::command]
pub fn custom_fields_delete(state: State<DbState>, id: String) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        conn.execute("DELETE FROM custom_fields WHERE id=?1", params![id])
            .map_err(|e| e.to_string())?;
        Ok(())
    })
}

#[tauri::command]
pub fn custom_field_values_get(
    state: State<DbState>,
    entity_id: String,
) -> Result<Vec<serde_json::Value>, String> {
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT cfv.id, cfv.field_id, cf.name, cf.field_type, cfv.value FROM custom_field_values cfv JOIN custom_fields cf ON cf.id = cfv.field_id WHERE cfv.entity_id=?1").map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![entity_id]).map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "id": r.get::<_, String>(0).unwrap_or_default(),
                "field_id": r.get::<_, String>(1).unwrap_or_default(),
                "name": r.get::<_, String>(2).unwrap_or_default(),
                "field_type": r.get::<_, String>(3).unwrap_or_default(),
                "value": r.get::<_, Option<String>>(4).unwrap_or(None),
            }));
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn custom_field_values_set(
    state: State<DbState>,
    entity_id: String,
    field_id: String,
    value: String,
) -> Result<(), String> {
    with_conn_mut(&state, |conn| {
        let existing: Option<String> = conn
            .query_row(
                "SELECT id FROM custom_field_values WHERE field_id=?1 AND entity_id=?2",
                params![field_id, entity_id],
                |r| r.get(0),
            )
            .ok();
        if let Some(eid) = existing {
            conn.execute(
                "UPDATE custom_field_values SET value=?1 WHERE id=?2",
                params![value, eid],
            )
            .map_err(|e| e.to_string())?;
        } else {
            conn.execute("INSERT INTO custom_field_values (id,field_id,entity_id,value) VALUES (?1,?2,?3,?4)", params![new_id(), field_id, entity_id, value]).map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}

// ---------------- Tags on entities ----------------

#[tauri::command]
pub fn entity_tags_list(
    state: State<DbState>,
    entity_type: String,
    entity_id: String,
) -> Result<Vec<String>, String> {
    with_conn(&state, |conn| {
        let mut stmt = conn.prepare("SELECT t.name FROM entity_tags et JOIN tags t ON t.id = et.tag_id WHERE et.entity_type=?1 AND et.entity_id=?2 ORDER BY t.name").map_err(|e| e.to_string())?;
        let mut rows = stmt
            .query(params![entity_type, entity_id])
            .map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(r.get::<_, String>(0).map_err(|e| e.to_string())?);
        }
        Ok(out)
    })
}

#[tauri::command]
pub fn entity_tags_set(
    state: State<DbState>,
    entity_type: String,
    entity_id: String,
    tags: Vec<String>,
) -> Result<(), String> {
    let nowv = now();
    with_conn_mut(&state, |conn| {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        tx.execute(
            "DELETE FROM entity_tags WHERE entity_type=?1 AND entity_id=?2",
            params![entity_type, entity_id],
        )
        .map_err(|e| e.to_string())?;
        for t in tags {
            let name = t.trim().to_string();
            if name.is_empty() {
                continue;
            }
            let tag_id: Option<String> = tx
                .query_row(
                    "SELECT id FROM tags WHERE workspace_id='default' AND name=?1",
                    params![name],
                    |r| r.get(0),
                )
                .ok();
            let tid = match tag_id {
                Some(x) => x,
                None => {
                    let nid = new_id();
                    tx.execute("INSERT INTO tags (id,workspace_id,name,created_at) VALUES (?1,'default',?2,?3)", params![nid, name, nowv]).map_err(|e| e.to_string())?;
                    nid
                }
            };
            tx.execute("INSERT OR IGNORE INTO entity_tags (tag_id,entity_type,entity_id) VALUES (?1,?2,?3)", params![tid, entity_type, entity_id]).map_err(|e| e.to_string())?;
        }
        tx.commit().map_err(|e| e.to_string())?;
        Ok(())
    })
}

// ---------------- Timeline ----------------

#[tauri::command]
pub fn timeline(
    state: State<DbState>,
    entity_type: String,
    entity_id: String,
) -> Result<Vec<serde_json::Value>, String> {
    with_conn(&state, |conn| {
        let mut out = Vec::new();
        let column = match entity_type.as_str() {
            "contact" => "contact_id",
            "company" => "company_id",
            "opportunity" => "opportunity_id",
            "lead" => "lead_id",
            _ => return Err("invalid entity type".to_string()),
        };
        let sql = format!(
            "SELECT id, type, title, description, status, scheduled_at, created_at FROM activities WHERE {column} = ?1 ORDER BY COALESCE(scheduled_at, created_at) DESC"
        );
        let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
        let mut rows = stmt.query(params![entity_id]).map_err(|e| e.to_string())?;
        while let Some(r) = rows.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "kind": "activity",
                "id": r.get::<_, String>(0).unwrap_or_default(),
                "type": r.get::<_, String>(1).unwrap_or_default(),
                "title": r.get::<_, String>(2).unwrap_or_default(),
                "description": r.get::<_, Option<String>>(3).unwrap_or(None),
                "status": r.get::<_, String>(4).unwrap_or_default(),
                "date": r.get::<_, Option<String>>(5).unwrap_or(None).or_else(|| r.get::<_, Option<String>>(6).unwrap_or(None)),
            }));
        }
        // audit events
        let mut stmt2 = conn.prepare("SELECT id, action, details, created_at FROM audit_events WHERE entity_type=?1 AND entity_id=?2 ORDER BY created_at DESC LIMIT 100").map_err(|e| e.to_string())?;
        let mut rows2 = stmt2
            .query(params![entity_type, entity_id])
            .map_err(|e| e.to_string())?;
        while let Some(r) = rows2.next().map_err(|e| e.to_string())? {
            out.push(json!({
                "kind": "audit",
                "id": r.get::<_, String>(0).unwrap_or_default(),
                "type": r.get::<_, String>(1).unwrap_or_default(),
                "title": format!("Operação: {}", r.get::<_, String>(1).unwrap_or_default()),
                "description": r.get::<_, Option<String>>(2).unwrap_or(None),
                "status": "done",
                "date": r.get::<_, Option<String>>(3).unwrap_or(None),
            }));
        }
        Ok(out)
    })
}

// ---------------- Reports ----------------

#[tauri::command]
pub fn report_query(
    state: State<DbState>,
    report_type: String,
    date_from: Option<String>,
    date_to: Option<String>,
) -> Result<Vec<serde_json::Value>, String> {
    with_conn(&state, |conn| {
        let mut out = Vec::new();
        let from = date_from.unwrap_or_else(|| "0000".to_string());
        let to = date_to.unwrap_or_else(|| "9999".to_string());
        match report_type.as_str() {
            "leads_by_origin" => {
                let mut stmt = conn.prepare("SELECT COALESCE(origin,'(sem origem)'), COUNT(*) FROM leads WHERE created_at BETWEEN ?1 AND ?2 GROUP BY origin ORDER BY COUNT(*) DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "value": r.get::<_, i64>(1).unwrap_or(0)}));
                }
            }
            "leads_by_status" => {
                let mut stmt = conn.prepare("SELECT COALESCE(status,'(sem status)'), COUNT(*) FROM leads WHERE created_at BETWEEN ?1 AND ?2 GROUP BY status ORDER BY COUNT(*) DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "value": r.get::<_, i64>(1).unwrap_or(0)}));
                }
            }
            "opportunities_by_stage" => {
                let mut stmt = conn.prepare("SELECT COALESCE(s.name,'(sem etapa)'), COUNT(*), COALESCE(SUM(o.estimated_value),0), COALESCE(SUM(o.weighted_value),0) FROM opportunities o LEFT JOIN pipeline_stages s ON s.id=o.stage_id WHERE o.created_at BETWEEN ?1 AND ?2 GROUP BY o.stage_id ORDER BY s.sort_order").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "count": r.get::<_, i64>(1).unwrap_or(0), "value": r.get::<_, f64>(2).unwrap_or(0.0), "weighted": r.get::<_, f64>(3).unwrap_or(0.0)}));
                }
            }
            "opportunities_by_owner" => {
                let mut stmt = conn.prepare("SELECT COALESCE(owner,'(sem responsável)'), COUNT(*), COALESCE(SUM(estimated_value),0), COALESCE(SUM(CASE WHEN status='won' THEN estimated_value ELSE 0 END),0) FROM opportunities WHERE created_at BETWEEN ?1 AND ?2 GROUP BY owner ORDER BY COUNT(*) DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "count": r.get::<_, i64>(1).unwrap_or(0), "value": r.get::<_, f64>(2).unwrap_or(0.0), "won": r.get::<_, f64>(3).unwrap_or(0.0)}));
                }
            }
            "won_opportunities" => {
                let mut stmt = conn.prepare("SELECT title, COALESCE(owner,''), estimated_value, close_date FROM opportunities WHERE status='won' AND created_at BETWEEN ?1 AND ?2 ORDER BY close_date DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"title": r.get::<_, String>(0).unwrap_or_default(), "owner": r.get::<_, String>(1).unwrap_or_default(), "value": r.get::<_, f64>(2).unwrap_or(0.0), "close_date": r.get::<_, Option<String>>(3).unwrap_or(None)}));
                }
            }
            "lost_opportunities" => {
                let mut stmt = conn.prepare("SELECT title, COALESCE(loss_reason,'(não informado)'), estimated_value, close_date FROM opportunities WHERE status='lost' AND created_at BETWEEN ?1 AND ?2 ORDER BY close_date DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"title": r.get::<_, String>(0).unwrap_or_default(), "loss_reason": r.get::<_, String>(1).unwrap_or_default(), "value": r.get::<_, f64>(2).unwrap_or(0.0), "close_date": r.get::<_, Option<String>>(3).unwrap_or(None)}));
                }
            }
            "loss_reasons" => {
                let mut stmt = conn.prepare("SELECT COALESCE(loss_reason,'(não informado)'), COUNT(*) FROM opportunities WHERE status='lost' AND created_at BETWEEN ?1 AND ?2 GROUP BY loss_reason ORDER BY COUNT(*) DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "value": r.get::<_, i64>(1).unwrap_or(0)}));
                }
            }
            "activities_by_period" => {
                let mut stmt = conn.prepare("SELECT substr(COALESCE(scheduled_at, created_at),1,10), COUNT(*) FROM activities WHERE COALESCE(scheduled_at, created_at) BETWEEN ?1 AND ?2 GROUP BY substr(COALESCE(scheduled_at, created_at),1,10) ORDER BY 1").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "value": r.get::<_, i64>(1).unwrap_or(0)}));
                }
            }
            "activities_by_owner" => {
                let mut stmt = conn.prepare("SELECT COALESCE(owner,'(sem responsável)'), COUNT(*) FROM activities WHERE created_at BETWEEN ?1 AND ?2 GROUP BY owner ORDER BY COUNT(*) DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"label": r.get::<_, String>(0).unwrap_or_default(), "value": r.get::<_, i64>(1).unwrap_or(0)}));
                }
            }
            "followups_pending" => {
                let mut stmt = conn.prepare("SELECT title, COALESCE(owner,''), scheduled_at FROM activities WHERE status='pending' AND type IN ('followup','call','email','meeting','whatsapp','visit') AND created_at BETWEEN ?1 AND ?2 ORDER BY scheduled_at").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"title": r.get::<_, String>(0).unwrap_or_default(), "owner": r.get::<_, String>(1).unwrap_or_default(), "scheduled_at": r.get::<_, Option<String>>(2).unwrap_or(None)}));
                }
            }
            "followups_overdue" => {
                let nowv = now();
                let mut stmt = conn.prepare("SELECT title, COALESCE(owner,''), scheduled_at FROM activities WHERE status='pending' AND scheduled_at IS NOT NULL AND scheduled_at < ?1 ORDER BY scheduled_at").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![nowv]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"title": r.get::<_, String>(0).unwrap_or_default(), "owner": r.get::<_, String>(1).unwrap_or_default(), "scheduled_at": r.get::<_, Option<String>>(2).unwrap_or(None)}));
                }
            }
            "clients_active" => {
                let mut stmt = conn.prepare("SELECT full_name, COALESCE(city,''), COALESCE(origin,''), updated_at FROM contacts WHERE status='active' AND created_at BETWEEN ?1 AND ?2 ORDER BY full_name").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"name": r.get::<_, String>(0).unwrap_or_default(), "city": r.get::<_, String>(1).unwrap_or_default(), "origin": r.get::<_, String>(2).unwrap_or_default(), "updated_at": r.get::<_, String>(3).unwrap_or_default()}));
                }
            }
            "clients_inactive" => {
                let mut stmt = conn.prepare("SELECT full_name, COALESCE(city,''), updated_at FROM contacts WHERE status='inactive' ORDER BY full_name").map_err(|e| e.to_string())?;
                let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"name": r.get::<_, String>(0).unwrap_or_default(), "city": r.get::<_, String>(1).unwrap_or_default(), "updated_at": r.get::<_, String>(2).unwrap_or_default()}));
                }
            }
            "monthly_evolution" => {
                let mut stmt = conn.prepare("SELECT substr(created_at,1,7) AS mes, COUNT(*), COALESCE(SUM(CASE WHEN status='won' THEN estimated_value ELSE 0 END),0) FROM opportunities WHERE created_at BETWEEN ?1 AND ?2 GROUP BY mes ORDER BY mes").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"month": r.get::<_, String>(0).unwrap_or_default(), "count": r.get::<_, i64>(1).unwrap_or(0), "won_value": r.get::<_, f64>(2).unwrap_or(0.0)}));
                }
            }
            "leads_conversion" => {
                let total: i64 = conn
                    .query_row(
                        "SELECT COUNT(*) FROM leads WHERE created_at BETWEEN ?1 AND ?2",
                        params![from, to],
                        |r| r.get(0),
                    )
                    .unwrap_or(0);
                let converted: i64 = conn.query_row("SELECT COUNT(*) FROM leads WHERE status='converted' AND created_at BETWEEN ?1 AND ?2", params![from, to], |r| r.get(0)).unwrap_or(0);
                let rate = if total > 0 {
                    converted as f64 / total as f64 * 100.0
                } else {
                    0.0
                };
                out.push(json!({"total": total, "converted": converted, "conversion_rate": rate}));
            }
            "products_associated" => {
                let mut stmt = conn.prepare("SELECT COALESCE(p.name, op.name), COUNT(*), COALESCE(SUM(op.total),0) FROM opportunity_products op LEFT JOIN products p ON p.id=op.product_id GROUP BY COALESCE(p.name, op.name) ORDER BY 3 DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"name": r.get::<_, String>(0).unwrap_or_default(), "count": r.get::<_, i64>(1).unwrap_or(0), "total": r.get::<_, f64>(2).unwrap_or(0.0)}));
                }
            }
            "proposals_issued" => {
                let mut stmt = conn.prepare("SELECT number, COALESCE(status,''), total, issue_date FROM proposals WHERE issue_date BETWEEN ?1 AND ?2 ORDER BY issue_date DESC").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"number": r.get::<_, String>(0).unwrap_or_default(), "status": r.get::<_, String>(1).unwrap_or_default(), "total": r.get::<_, f64>(2).unwrap_or(0.0), "issue_date": r.get::<_, String>(3).unwrap_or_default()}));
                }
            }
            "customers" => {
                let mut stmt = conn.prepare("SELECT full_name, COALESCE(city,''), status, COALESCE(owner,''), created_at FROM contacts WHERE created_at BETWEEN ?1 AND ?2 ORDER BY full_name").map_err(|e| e.to_string())?;
                let mut rows = stmt.query(params![from, to]).map_err(|e| e.to_string())?;
                while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                    out.push(json!({"name": r.get::<_, String>(0).unwrap_or_default(), "city": r.get::<_, String>(1).unwrap_or_default(), "status": r.get::<_, String>(2).unwrap_or_default(), "owner": r.get::<_, String>(3).unwrap_or_default(), "created_at": r.get::<_, String>(4).unwrap_or_default()}));
                }
            }
            _ => return Err(format!("relatório desconhecido: {}", report_type)),
        }
        Ok(out)
    })
}

// ---------------- CSV with options ----------------

#[tauri::command]
pub fn export_csv_opts(
    state: State<DbState>,
    entity: String,
    path: String,
    delimiter: Option<String>,
    bom: Option<bool>,
    include_header: Option<bool>,
) -> Result<(), String> {
    let delim_byte = delimiter
        .unwrap_or_else(|| ",".to_string())
        .bytes()
        .next()
        .unwrap_or(b',');
    let use_bom = bom.unwrap_or(false);
    let header = include_header.unwrap_or(true);
    with_conn(&state, |conn| {
        let (headers, rows) = crate::commands::gather_rows(conn, &entity)?;
        let mut wtr = csv::WriterBuilder::new()
            .delimiter(delim_byte)
            .from_writer(Vec::<u8>::new());
        if header {
            wtr.write_record(&headers).map_err(|e| e.to_string())?;
        }
        for r in &rows {
            wtr.write_record(r).map_err(|e| e.to_string())?;
        }
        let data = wtr.into_inner().map_err(|e| e.to_string())?;
        if use_bom {
            let mut buf: Vec<u8> = vec![0xEF, 0xBB, 0xBF];
            buf.extend_from_slice(&data);
            std::fs::write(&path, buf).map_err(|e| e.to_string())?;
        } else {
            std::fs::write(&path, data).map_err(|e| e.to_string())?;
        }
        Ok(())
    })
}

// ---------------- Import preview & XLSX/ODS import ----------------

#[derive(Serialize)]
pub struct ImportPreview {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub total_rows: usize,
}

#[tauri::command]
pub fn import_preview(path: String, max_rows: Option<usize>) -> Result<ImportPreview, String> {
    let limit = max_rows.unwrap_or(10);
    let ext = std::path::Path::new(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let (headers, all_rows) = match ext.as_str() {
        "xlsx" | "xls" | "ods" => read_spreadsheet(&path)?,
        _ => read_csv_file(&path)?,
    };
    let total = all_rows.len();
    let rows = all_rows.into_iter().take(limit).collect();
    Ok(ImportPreview {
        headers,
        rows,
        total_rows: total,
    })
}

fn read_csv_file(path: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let mut rdr = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(path)
        .map_err(|e| e.to_string())?;
    let headers: Vec<String> = rdr
        .headers()
        .map_err(|e| e.to_string())?
        .iter()
        .map(|h| h.trim().trim_start_matches('\u{feff}').to_string())
        .collect();
    let mut rows = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| e.to_string())?;
        rows.push(
            (0..headers.len())
                .map(|i| rec.get(i).unwrap_or("").to_string())
                .collect(),
        );
    }
    Ok((headers, rows))
}

fn read_spreadsheet(path: &str) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    use calamine::{Data, Reader, open_workbook_auto};
    let mut wb = open_workbook_auto(path).map_err(|e| e.to_string())?;
    let range = wb
        .worksheet_range_at(0)
        .ok_or_else(|| "planilha vazia".to_string())?
        .map_err(|e| e.to_string())?;
    let mut headers = Vec::new();
    let mut rows = Vec::new();
    for (i, row) in range.rows().enumerate() {
        let vals: Vec<String> = row
            .iter()
            .map(|c| match c {
                Data::Empty => String::new(),
                Data::String(s) => s.clone(),
                Data::Float(f) => {
                    if f.fract() == 0.0 {
                        format!("{}", *f as i64)
                    } else {
                        f.to_string()
                    }
                }
                Data::Int(n) => n.to_string(),
                Data::Bool(b) => b.to_string(),
                Data::DateTime(d) => d.to_string(),
                Data::DateTimeIso(s) => s.clone(),
                Data::DurationIso(s) => s.clone(),
                Data::Error(_) => String::new(),
            })
            .collect();
        if i == 0 {
            headers = vals;
        } else {
            rows.push(vals);
        }
    }
    // pad rows to header length
    for r in rows.iter_mut() {
        while r.len() < headers.len() {
            r.push(String::new());
        }
    }
    Ok((headers, rows))
}

#[derive(Deserialize)]
pub struct ImportMapping {
    pub entity: String,
    pub path: String,
    /// Map of entity field -> source header name
    pub mapping: serde_json::Value,
    pub update_existing: Option<bool>,
}

#[tauri::command]
pub fn import_data(
    state: State<DbState>,
    mapping: ImportMapping,
) -> Result<serde_json::Value, String> {
    let ext = std::path::Path::new(&mapping.path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();
    let (headers, rows) = match ext.as_str() {
        "xlsx" | "xls" | "ods" => read_spreadsheet(&mapping.path)?,
        _ => read_csv_file(&mapping.path)?,
    };
    let map = mapping
        .mapping
        .as_object()
        .ok_or_else(|| "mapeamento inválido".to_string())?;
    let mut imported = 0usize;
    let mut skipped = 0usize;
    let mut rejected = 0usize;
    let mut errors: Vec<String> = Vec::new();
    let nowv = now();

    // Pre-compute column indices per target field
    let mut field_indices: Vec<(String, usize)> = Vec::new();
    for (field, source) in map {
        if let Some(src) = source.as_str()
            && let Some(idx) = headers.iter().position(|h| h == src)
        {
            field_indices.push((field.clone(), idx));
        }
    }
    let get_val = |row: &Vec<String>, field: &str| -> Option<String> {
        field_indices
            .iter()
            .find(|(f, _)| f == field)
            .and_then(|(_, idx)| row.get(*idx))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
    };

    with_conn_mut(&state, |conn| {
        let tx = conn.transaction().map_err(|e| e.to_string())?;
        for (row_num, row) in rows.iter().enumerate() {
            let result: Result<bool, String> = match mapping.entity.as_str() {
                "contacts" => {
                    let name = match get_val(row, "full_name") {
                        Some(n) => n,
                        None => {
                            rejected += 1;
                            errors
                                .push(format!("Linha {}: nome completo obrigatório", row_num + 2));
                            continue;
                        }
                    };
                    let cpf = get_val(row, "cpf");
                    let email = get_val(row, "email");
                    // duplicate detection by cpf
                    let existing: Option<String> = if let Some(ref c) = cpf {
                        tx.query_row(
                            "SELECT id FROM contacts WHERE cpf=?1 AND workspace_id='default'",
                            params![c],
                            |r| r.get(0),
                        )
                        .ok()
                    } else {
                        None
                    };
                    if let Some(eid) = existing {
                        if mapping.update_existing.unwrap_or(false) {
                            tx.execute("UPDATE contacts SET full_name=?1, job_title=COALESCE(?2,job_title), origin=COALESCE(?3,origin), segment=COALESCE(?4,segment), notes=COALESCE(?5,notes), updated_at=?6 WHERE id=?7",
                                params![name, get_val(row,"job_title"), get_val(row,"origin"), get_val(row,"segment"), get_val(row,"notes"), nowv, eid]).map_err(|e| e.to_string())?;
                            imported += 1;
                            Ok(true)
                        } else {
                            skipped += 1;
                            Ok(false)
                        }
                    } else {
                        let id = new_id();
                        tx.execute("INSERT INTO contacts (id,workspace_id,full_name,preferred_name,cpf,job_title,origin,segment,status,notes,created_at,updated_at) VALUES (?1,'default',?2,?3,?4,?5,?6,?7,?8,?9,?10,?10)",
                            params![id, name, get_val(row,"preferred_name"), cpf, get_val(row,"job_title"), get_val(row,"origin"), get_val(row,"segment"), get_val(row,"status").unwrap_or_else(|| "active".to_string()), get_val(row,"notes"), nowv]).map_err(|e| e.to_string())?;
                        if let Some(em) = email {
                            tx.execute("INSERT INTO contact_methods (id,contact_id,kind,value,is_primary,created_at) VALUES (?1,?2,'email',?3,1,?4)", params![new_id(), id, em, nowv]).map_err(|e| e.to_string())?;
                        }
                        if let Some(ph) = get_val(row, "phone") {
                            tx.execute("INSERT INTO contact_methods (id,contact_id,kind,value,is_primary,created_at) VALUES (?1,?2,'phone',?3,1,?4)", params![new_id(), id, ph, nowv]).map_err(|e| e.to_string())?;
                        }
                        tx.execute("INSERT INTO search_index (entity_type,entity_id,title,content) VALUES ('contact',?1,?2,?3)", params![id, name, get_val(row,"notes").unwrap_or_default()]).map_err(|e| e.to_string())?;
                        tx.execute("INSERT INTO audit_events (id,workspace_id,entity_type,entity_id,action,created_at) VALUES (?1,'default','contact',?2,'import',?3)", params![new_id(), id, nowv]).map_err(|e| e.to_string())?;
                        imported += 1;
                        Ok(true)
                    }
                }
                "companies" => {
                    let name = match get_val(row, "legal_name") {
                        Some(n) => n,
                        None => {
                            rejected += 1;
                            errors.push(format!("Linha {}: razão social obrigatória", row_num + 2));
                            continue;
                        }
                    };
                    let cnpj = get_val(row, "cnpj");
                    let existing: Option<String> = if let Some(ref c) = cnpj {
                        tx.query_row(
                            "SELECT id FROM companies WHERE cnpj=?1 AND workspace_id='default'",
                            params![c],
                            |r| r.get(0),
                        )
                        .ok()
                    } else {
                        None
                    };
                    if let Some(eid) = existing {
                        if mapping.update_existing.unwrap_or(false) {
                            tx.execute("UPDATE companies SET legal_name=?1, city=COALESCE(?2,city), state=COALESCE(?3,state), updated_at=?4 WHERE id=?5", params![name, get_val(row,"city"), get_val(row,"state"), nowv, eid]).map_err(|e| e.to_string())?;
                            imported += 1;
                            Ok(true)
                        } else {
                            skipped += 1;
                            Ok(false)
                        }
                    } else {
                        let id = new_id();
                        tx.execute("INSERT INTO companies (id,workspace_id,legal_name,trade_name,cnpj,segment,city,state,status,notes,created_at,updated_at) VALUES (?1,'default',?2,?3,?4,?5,?6,?7,?8,?9,?10,?10)",
                            params![id, name, get_val(row,"trade_name"), cnpj, get_val(row,"segment"), get_val(row,"city"), get_val(row,"state"), get_val(row,"status").unwrap_or_else(|| "active".to_string()), get_val(row,"notes"), nowv]).map_err(|e| e.to_string())?;
                        imported += 1;
                        Ok(true)
                    }
                }
                "leads" => {
                    let title = match get_val(row, "title") {
                        Some(n) => n,
                        None => {
                            rejected += 1;
                            errors.push(format!("Linha {}: título obrigatório", row_num + 2));
                            continue;
                        }
                    };
                    let id = new_id();
                    let est: Option<f64> = get_val(row, "estimated_value")
                        .and_then(|s| s.replace(',', ".").parse().ok());
                    tx.execute("INSERT INTO leads (id,workspace_id,title,origin,owner,status,estimated_value,created_at,updated_at) VALUES (?1,'default',?2,?3,?4,?5,?6,?7,?7)",
                        params![id, title, get_val(row,"origin"), get_val(row,"owner"), get_val(row,"status").unwrap_or_else(|| "new".to_string()), est, nowv]).map_err(|e| e.to_string())?;
                    imported += 1;
                    Ok(true)
                }
                _ => Err(format!(
                    "entidade não suportada para importação: {}",
                    mapping.entity
                )),
            };
            if let Err(e) = result {
                rejected += 1;
                if errors.len() < 50 {
                    errors.push(format!("Linha {}: {}", row_num + 2, e));
                }
            }
        }
        tx.execute("INSERT INTO import_jobs (id,workspace_id,source_format,file_name,status,imported_count,skipped_count,rejected_count,details,created_at) VALUES (?1,'default',?2,?3,'completed',?4,?5,?6,?7,?8)",
            params![new_id(), ext, std::path::Path::new(&mapping.path).file_name().and_then(|s| s.to_str()).unwrap_or("arquivo"), imported as i64, skipped as i64, rejected as i64, errors.join("\n"), nowv]).map_err(|e| e.to_string())?;
        tx.commit().map_err(|e| e.to_string())?;
        Ok(
            json!({"imported": imported, "skipped": skipped, "rejected": rejected, "errors": errors}),
        )
    })
}

// ---------------- Workspace export package ----------------

#[tauri::command]
pub fn export_workspace(state: State<DbState>, path: String) -> Result<serde_json::Value, String> {
    use sha2::{Digest, Sha256};
    use std::io::Write;
    with_conn(&state, |conn| {
        let file = std::fs::File::create(&path).map_err(|e| e.to_string())?;
        let mut zip = zip::ZipWriter::new(file);
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Deflated);
        let tables = [
            "workspaces",
            "contacts",
            "contact_methods",
            "companies",
            "leads",
            "pipelines",
            "pipeline_stages",
            "opportunities",
            "opportunity_products",
            "products",
            "activities",
            "tasks",
            "proposals",
            "proposal_items",
            "tags",
            "entity_tags",
            "custom_fields",
            "custom_field_values",
            "notes",
            "audit_events",
            "saved_reports",
            "saved_filters",
            "app_settings",
        ];
        let mut manifest_entries: Vec<serde_json::Value> = Vec::new();
        for table in tables {
            let mut stmt = conn
                .prepare(&format!("SELECT * FROM {table}"))
                .map_err(|e| e.to_string())?;
            let col_names: Vec<String> =
                stmt.column_names().iter().map(|s| s.to_string()).collect();
            let mut rows = stmt.query([]).map_err(|e| e.to_string())?;
            let mut arr = Vec::new();
            while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                let mut obj = serde_json::Map::new();
                for (i, name) in col_names.iter().enumerate() {
                    let v: rusqlite::types::Value = r.get(i).map_err(|e| e.to_string())?;
                    let jv = match v {
                        rusqlite::types::Value::Null => serde_json::Value::Null,
                        rusqlite::types::Value::Integer(x) => json!(x),
                        rusqlite::types::Value::Real(x) => json!(x),
                        rusqlite::types::Value::Text(x) => json!(x),
                        rusqlite::types::Value::Blob(_) => json!("[blob]"),
                    };
                    obj.insert(name.clone(), jv);
                }
                arr.push(serde_json::Value::Object(obj));
            }
            let content = serde_json::to_string_pretty(&arr).map_err(|e| e.to_string())?;
            let mut hasher = Sha256::new();
            hasher.update(content.as_bytes());
            let hash = format!("{:x}", hasher.finalize());
            zip.start_file(format!("data/{table}.json"), opts)
                .map_err(|e| e.to_string())?;
            zip.write_all(content.as_bytes())
                .map_err(|e| e.to_string())?;
            manifest_entries.push(json!({"table": table, "file": format!("data/{table}.json"), "rows": arr.len(), "sha256": hash}));
        }
        // schema dump
        let schema: Vec<String> = {
            let mut s = conn
                .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY type, name")
                .map_err(|e| e.to_string())?;
            let mut rows = s.query([]).map_err(|e| e.to_string())?;
            let mut v = Vec::new();
            while let Some(r) = rows.next().map_err(|e| e.to_string())? {
                v.push(r.get::<_, String>(0).unwrap_or_default());
            }
            v
        };
        let schema_sql = schema.join(";\n") + ";";
        zip.start_file("schema.sql", opts)
            .map_err(|e| e.to_string())?;
        zip.write_all(schema_sql.as_bytes())
            .map_err(|e| e.to_string())?;
        let manifest = json!({
            "format": "korvetlia-prospect-workspace-export",
            "schema_version": 1,
            "exported_at": now(),
            "app_version": "1.0.0",
            "files": manifest_entries,
            "schema_file": "schema.sql",
        });
        zip.start_file("manifest.json", opts)
            .map_err(|e| e.to_string())?;
        zip.write_all(
            serde_json::to_string_pretty(&manifest)
                .map_err(|e| e.to_string())?
                .as_bytes(),
        )
        .map_err(|e| e.to_string())?;
        zip.finish().map_err(|e| e.to_string())?;
        Ok(manifest)
    })
}

// ---------------- Backup helpers ----------------

#[tauri::command]
pub fn backup_default_dir(state: State<DbState>) -> Result<String, String> {
    let guard = state.db_path.lock().map_err(|e| e.to_string())?;
    let db = guard
        .as_ref()
        .ok_or_else(|| "banco não inicializado".to_string())?;
    let dir = db
        .parent()
        .map(|p| p.join("backups"))
        .unwrap_or_else(|| std::path::PathBuf::from("backups"));
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir.to_string_lossy().to_string())
}

#[tauri::command]
pub fn backup_restore_current(
    state: State<DbState>,
    backup_path: String,
) -> Result<String, String> {
    // Verify backup integrity first
    let check =
        rusqlite::Connection::open(&backup_path).map_err(|e| format!("backup inválido: {e}"))?;
    let integrity: String = check
        .query_row("PRAGMA integrity_check", [], |r| r.get(0))
        .map_err(|e| e.to_string())?;
    if integrity != "ok" {
        return Err(format!("backup corrompido: {integrity}"));
    }
    drop(check);
    let path_guard = state.db_path.lock().map_err(|e| e.to_string())?;
    let db_path = path_guard
        .as_ref()
        .ok_or_else(|| "banco não inicializado".to_string())?
        .clone();
    // Use SQLite backup API via rusqlite::backup for consistency
    let src = rusqlite::Connection::open(&backup_path).map_err(|e| e.to_string())?;
    {
        let mut guard = state.conn.lock().map_err(|e| e.to_string())?;
        let dst = guard
            .as_mut()
            .ok_or_else(|| "banco não inicializado".to_string())?;
        let backup = rusqlite::backup::Backup::new(&src, dst).map_err(|e| e.to_string())?;
        backup
            .run_to_completion(100, std::time::Duration::from_millis(50), None)
            .map_err(|e| e.to_string())?;
    }
    Ok(db_path.to_string_lossy().to_string())
}

#[tauri::command]
pub fn db_integrity_check(state: State<DbState>) -> Result<String, String> {
    with_conn(&state, |conn| {
        let integrity: String = conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .map_err(|e| e.to_string())?;
        let fk: i64 = conn
            .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |r| {
                r.get(0)
            })
            .unwrap_or(0);
        Ok(format!("{integrity}; foreign_key_violations={fk}"))
    })
}

#[tauri::command]
pub fn backup_prune(dest_dir: String, keep: usize) -> Result<usize, String> {
    let mut files: Vec<(std::time::SystemTime, std::path::PathBuf)> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&dest_dir) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with("korvetlia-prospect-backup-")
                && name.ends_with(".db")
                && let Ok(meta) = e.metadata()
                && let Ok(m) = meta.modified()
            {
                files.push((m, e.path()));
            }
        }
    }
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    let mut removed = 0;
    for (_, p) in files.into_iter().skip(keep) {
        if std::fs::remove_file(&p).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}
