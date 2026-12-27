use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Contact {
    pub id: String,
    pub workspace_id: String,
    pub full_name: String,
    pub preferred_name: Option<String>,
    pub cpf: Option<String>,
    pub job_title: Option<String>,
    pub company_id: Option<String>,
    pub origin: Option<String>,
    pub segment: Option<String>,
    pub status: String,
    pub interest_level: Option<String>,
    pub potential: Option<String>,
    pub notes: Option<String>,
    pub last_interaction_at: Option<String>,
    pub next_contact_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub methods: Vec<ContactMethod>,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContactMethod {
    pub id: String,
    pub contact_id: String,
    pub kind: String,
    pub value: String,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Company {
    pub id: String,
    pub workspace_id: String,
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
    pub status: String,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lead {
    pub id: String,
    pub workspace_id: String,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub title: String,
    pub origin: Option<String>,
    pub campaign: Option<String>,
    pub owner: Option<String>,
    pub status: String,
    pub temperature: Option<String>,
    pub estimated_value: Option<f64>,
    pub probability: Option<f64>,
    pub next_step: Option<String>,
    pub first_contact_at: Option<String>,
    pub last_contact_at: Option<String>,
    pub expected_conversion_at: Option<String>,
    pub disqualification_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pipeline {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub description: Option<String>,
    pub color: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
    pub stages: Vec<PipelineStage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PipelineStage {
    pub id: String,
    pub pipeline_id: String,
    pub name: String,
    pub sort_order: i64,
    pub color: Option<String>,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: String,
    pub workspace_id: String,
    pub title: String,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub pipeline_id: String,
    pub stage_id: String,
    pub estimated_value: f64,
    pub currency: String,
    pub probability: f64,
    pub weighted_value: f64,
    pub owner: Option<String>,
    pub origin: Option<String>,
    pub open_date: String,
    pub expected_close_date: Option<String>,
    pub close_date: Option<String>,
    pub status: String,
    pub competitors: Option<String>,
    pub next_action: Option<String>,
    pub loss_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub code: Option<String>,
    pub sku: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub unit: Option<String>,
    pub price: Option<f64>,
    pub currency: String,
    pub is_active: bool,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Activity {
    pub id: String,
    pub workspace_id: String,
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
    pub status: String,
    pub next_action: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub workspace_id: String,
    pub title: String,
    pub description: Option<String>,
    pub priority: String,
    pub due_at: Option<String>,
    pub status: String,
    pub recurrence: Option<String>,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub opportunity_id: Option<String>,
    pub owner: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tag {
    pub id: String,
    pub workspace_id: String,
    pub name: String,
    pub color: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Proposal {
    pub id: String,
    pub workspace_id: String,
    pub number: String,
    pub opportunity_id: Option<String>,
    pub contact_id: Option<String>,
    pub company_id: Option<String>,
    pub issue_date: String,
    pub validity_date: Option<String>,
    pub status: String,
    pub currency: String,
    pub subtotal: f64,
    pub discount: f64,
    pub total: f64,
    pub terms: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardStats {
    pub contacts_total: i64,
    pub leads_total: i64,
    pub leads_new: i64,
    pub leads_qualified: i64,
    pub customers_active: i64,
    pub companies_total: i64,
    pub opportunities_open: i64,
    pub opportunities_won: i64,
    pub opportunities_lost: i64,
    pub pipeline_value: f64,
    pub pipeline_weighted: f64,
    pub won_value: f64,
    pub conversion_rate: f64,
    pub activities_pending: i64,
    pub activities_overdue: i64,
    pub tasks_pending: i64,
    pub tasks_overdue: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SearchResult {
    pub entity_type: String,
    pub entity_id: String,
    pub title: String,
    pub snippet: String,
}
