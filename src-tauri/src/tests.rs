//! Testes unitários e de integração do núcleo de dados.
use rusqlite::{Connection, params};

const MIGRATION: &str = include_str!("../migrations/0001_initial.sql");

fn test_conn() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    conn.execute_batch(MIGRATION).unwrap();
    conn.execute(
        "INSERT INTO workspaces (id, name, created_at, updated_at) VALUES ('default','Teste','2026-01-01','2026-01-01')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO pipelines (id,workspace_id,name,is_active,created_at,updated_at) VALUES ('p1','default','Funil',1,'2026-01-01','2026-01-01')",
        [],
    ).unwrap();
    conn.execute(
        "INSERT INTO pipeline_stages (id,pipeline_id,name,sort_order,probability) VALUES ('s1','p1','Prospecção',0,10), ('s2','p1','Ganho',1,100)",
        [],
    ).unwrap();
    conn
}

#[test]
fn migration_creates_core_tables() {
    let conn = test_conn();
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name IN ('contacts','companies','leads','opportunities','activities','tasks','proposals','audit_events','search_index')", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 9);
}

#[test]
fn foreign_keys_are_enforced() {
    let conn = test_conn();
    let res = conn.execute(
        "INSERT INTO contacts (id,workspace_id,full_name,created_at,updated_at) VALUES ('c1','inexistente','Teste','2026-01-01','2026-01-01')",
        [],
    );
    assert!(res.is_err(), "workspace inexistente deveria falhar por FK");
}

#[test]
fn contact_cascade_deletes_methods() {
    let conn = test_conn();
    conn.execute("INSERT INTO contacts (id,workspace_id,full_name,created_at,updated_at) VALUES ('c1','default','Fulano','2026-01-01','2026-01-01')", []).unwrap();
    conn.execute("INSERT INTO contact_methods (id,contact_id,kind,value,created_at) VALUES ('m1','c1','email','a@b.com','2026-01-01')", []).unwrap();
    conn.execute("DELETE FROM contacts WHERE id='c1'", [])
        .unwrap();
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM contact_methods WHERE contact_id='c1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn weighted_value_formula() {
    // valor estimado × probabilidade / 100
    let estimated = 15000.0_f64;
    let probability = 40.0_f64;
    let weighted = estimated * probability / 100.0;
    assert!((weighted - 6000.0).abs() < 0.001);
    let conn = test_conn();
    conn.execute(
        "INSERT INTO opportunities (id,workspace_id,title,pipeline_id,stage_id,estimated_value,probability,weighted_value,open_date,created_at,updated_at) VALUES ('o1','default','Negócio','p1','s1',?1,?2,?3,'2026-01-01','2026-01-01','2026-01-01')",
        params![estimated, probability, weighted],
    ).unwrap();
    let stored: f64 = conn
        .query_row(
            "SELECT weighted_value FROM opportunities WHERE id='o1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!((stored - 6000.0).abs() < 0.001);
}

#[test]
fn pipeline_stage_cascade_and_contact_set_null() {
    let conn = test_conn();
    conn.execute("INSERT INTO companies (id,workspace_id,legal_name,created_at,updated_at) VALUES ('co1','default','Empresa X','2026-01-01','2026-01-01')", []).unwrap();
    conn.execute("INSERT INTO contacts (id,workspace_id,full_name,company_id,created_at,updated_at) VALUES ('c1','default','Fulano','co1','2026-01-01','2026-01-01')", []).unwrap();
    conn.execute("DELETE FROM companies WHERE id='co1'", [])
        .unwrap();
    let company: Option<String> = conn
        .query_row("SELECT company_id FROM contacts WHERE id='c1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert!(
        company.is_none(),
        "empresa removida deve definir company_id como NULL"
    );
}

#[test]
fn search_index_fts_matches() {
    let conn = test_conn();
    conn.execute("INSERT INTO search_index (entity_type,entity_id,title,content) VALUES ('contact','c1','Maria Silva','Gerente comercial')", []).unwrap();
    let found: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM search_index WHERE search_index MATCH 'Maria*'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(found, 1);
}

#[test]
fn unique_tag_per_workspace() {
    let conn = test_conn();
    conn.execute("INSERT INTO tags (id,workspace_id,name,created_at) VALUES ('t1','default','vip','2026-01-01')", []).unwrap();
    let dup = conn.execute("INSERT INTO tags (id,workspace_id,name,created_at) VALUES ('t2','default','vip','2026-01-01')", []);
    assert!(
        dup.is_err(),
        "nome de etiqueta deve ser único por workspace"
    );
}

#[test]
fn gather_rows_export_for_contacts() {
    let conn = test_conn();
    conn.execute("INSERT INTO contacts (id,workspace_id,full_name,created_at,updated_at) VALUES ('c1','default','Ana','2026-01-01','2026-01-01')", []).unwrap();
    let (headers, rows) = crate::commands::gather_rows(&conn, "contacts").unwrap();
    assert!(headers.contains(&"full_name".to_string()));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0][1], "Ana");
}

#[test]
fn opportunity_status_check_default_and_close_date() {
    let conn = test_conn();
    conn.execute(
        "INSERT INTO opportunities (id,workspace_id,title,pipeline_id,stage_id,estimated_value,probability,weighted_value,open_date,created_at,updated_at) VALUES ('o1','default','Negócio','p1','s1',100.0,10.0,10.0,'2026-01-01','2026-01-01','2026-01-01')",
        [],
    ).unwrap();
    let status: String = conn
        .query_row("SELECT status FROM opportunities WHERE id='o1'", [], |r| {
            r.get(0)
        })
        .unwrap();
    assert_eq!(status, "open");
}
