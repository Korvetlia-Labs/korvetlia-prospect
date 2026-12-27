import { invoke } from '@tauri-apps/api/core'

export const api = {
  appInfo: () => invoke<any>('app_info'),
  dbStatus: () => invoke<string>('db_status'),
  workspaceEnsure: () => invoke<string>('workspace_ensure'),
  // contacts
  contactsList: (workspaceId?: string, query?: string) => invoke<any[]>('contacts_list', { workspaceId, query }),
  contactsGet: (id: string) => invoke<any>('contacts_get', { id }),
  contactsCreate: (input: any, workspaceId?: string) => invoke<string>('contacts_create', { workspaceId, input }),
  contactsUpdate: (id: string, input: any) => invoke<void>('contacts_update', { id, input }),
  contactsDelete: (id: string) => invoke<void>('contacts_delete', { id }),
  contactsSearch: (query: string) => invoke<any[]>('contacts_search', { query }),
  // companies
  companiesList: (workspaceId?: string) => invoke<any[]>('companies_list', { workspaceId }),
  companiesCreate: (input: any, workspaceId?: string) => invoke<string>('companies_create', { workspaceId, input }),
  companiesUpdate: (id: string, input: any) => invoke<void>('companies_update', { id, input }),
  companiesDelete: (id: string) => invoke<void>('companies_delete', { id }),
  // leads
  leadsList: (workspaceId?: string) => invoke<any[]>('leads_list', { workspaceId }),
  leadsCreate: (input: any, workspaceId?: string) => invoke<string>('leads_create', { workspaceId, input }),
  leadsUpdate: (id: string, input: any) => invoke<void>('leads_update', { id, input }),
  leadsDelete: (id: string) => invoke<void>('leads_delete', { id }),
  // pipelines
  pipelinesList: (workspaceId?: string) => invoke<any[]>('pipelines_list', { workspaceId }),
  pipelinesCreate: (input: any, workspaceId?: string) => invoke<string>('pipelines_create', { workspaceId, input }),
  pipelinesUpdate: (id: string, input: any) => invoke<void>('pipelines_update', { id, input }),
  pipelinesDelete: (id: string) => invoke<void>('pipelines_delete', { id }),
  stagesList: (pipelineId: string) => invoke<any[]>('stages_list', { pipelineId }),
  stagesCreate: (input: any) => invoke<string>('stages_create', { input }),
  // opportunities
  opportunitiesList: (workspaceId?: string, pipelineId?: string) => invoke<any[]>('opportunities_list', { workspaceId, pipelineId }),
  opportunitiesCreate: (input: any, workspaceId?: string) => invoke<string>('opportunities_create', { workspaceId, input }),
  opportunitiesUpdate: (id: string, input: any) => invoke<void>('opportunities_update', { id, input }),
  opportunitiesMove: (id: string, stageId: string, status?: string) => invoke<void>('opportunities_move', { id, stageId, status }),
  opportunitiesDelete: (id: string) => invoke<void>('opportunities_delete', { id }),
  // activities
  activitiesList: (workspaceId?: string) => invoke<any[]>('activities_list', { workspaceId }),
  activitiesCreate: (input: any, workspaceId?: string) => invoke<string>('activities_create', { workspaceId, input }),
  activitiesUpdate: (id: string, input: any) => invoke<void>('activities_update', { id, input }),
  activitiesDelete: (id: string) => invoke<void>('activities_delete', { id }),
  // tasks
  tasksList: (workspaceId?: string) => invoke<any[]>('tasks_list', { workspaceId }),
  tasksCreate: (input: any, workspaceId?: string) => invoke<string>('tasks_create', { workspaceId, input }),
  tasksUpdate: (id: string, input: any) => invoke<void>('tasks_update', { id, input }),
  tasksDelete: (id: string) => invoke<void>('tasks_delete', { id }),
  // tags
  tagsList: (workspaceId?: string) => invoke<any[]>('tags_list', { workspaceId }),
  tagsCreate: (input: any, workspaceId?: string) => invoke<string>('tags_create', { workspaceId, input }),
  tagsDelete: (id: string) => invoke<void>('tags_delete', { id }),
  // products
  productsList: (workspaceId?: string) => invoke<any[]>('products_list', { workspaceId }),
  productsCreate: (input: any, workspaceId?: string) => invoke<string>('products_create', { workspaceId, input }),
  productsUpdate: (id: string, input: any) => invoke<void>('products_update', { id, input }),
  productsDelete: (id: string) => invoke<void>('products_delete', { id }),
  // proposals
  proposalsList: (workspaceId?: string) => invoke<any[]>('proposals_list', { workspaceId }),
  proposalsCreate: (input: any, workspaceId?: string) => invoke<string>('proposals_create', { workspaceId, input }),
  // dashboard
  dashboardStats: (workspaceId?: string) => invoke<any>('dashboard_stats', { workspaceId }),
  // search
  globalSearch: (query: string) => invoke<any[]>('global_search', { query }),
  // export/import/backup
  exportCsv: (entity: string, path: string) => invoke<void>('export_csv', { entity, path }),
  exportTsv: (entity: string, path: string) => invoke<void>('export_tsv', { entity, path }),
  exportXlsx: (entity: string, path: string) => invoke<void>('export_xlsx', { entity, path }),
  exportOds: (entity: string, path: string) => invoke<void>('export_ods', { entity, path }),
  exportJson: (entity: string, path: string) => invoke<void>('export_json', { entity, path }),
  exportPdf: (entity: string, path: string) => invoke<void>('export_pdf', { entity, path }),
  importCsv: (entity: string, path: string) => invoke<string>('import_csv', { entity, path }),
  backupCreate: (destDir: string) => invoke<string>('backup_create', { destDir }),
  backupList: (destDir: string) => invoke<string[]>('backup_list', { destDir }),
  backupRestore: (backupPath: string, dbPath: string) => invoke<void>('backup_restore', { backupPath, dbPath }),
  // settings
  settingsGet: (key: string) => invoke<string | null>('settings_get', { key }),
  settingsSet: (key: string, value: string) => invoke<void>('settings_set', { key, value }),
  // advanced
  pipelineEnsureDefault: () => invoke<string>('pipeline_ensure_default'),
  stagesUpdate: (id: string, name: string, sortOrder: number, probability: number) => invoke<void>('stages_update', { id, name, sortOrder, probability }),
  stagesDelete: (id: string) => invoke<void>('stages_delete', { id }),
  contactsDuplicates: () => invoke<any[]>('contacts_duplicates'),
  customFieldsList: (entityType?: string) => invoke<any[]>('custom_fields_list', { entityType }),
  customFieldsCreate: (input: any) => invoke<string>('custom_fields_create', { input }),
  customFieldsDelete: (id: string) => invoke<void>('custom_fields_delete', { id }),
  customFieldValuesGet: (entityId: string) => invoke<any[]>('custom_field_values_get', { entityId }),
  customFieldValuesSet: (entityId: string, fieldId: string, value: string) => invoke<void>('custom_field_values_set', { entityId, fieldId, value }),
  entityTagsList: (entityType: string, entityId: string) => invoke<string[]>('entity_tags_list', { entityType, entityId }),
  entityTagsSet: (entityType: string, entityId: string, tags: string[]) => invoke<void>('entity_tags_set', { entityType, entityId, tags }),
  timeline: (entityType: string, entityId: string) => invoke<any[]>('timeline', { entityType, entityId }),
  reportQuery: (reportType: string, dateFrom?: string, dateTo?: string) => invoke<any[]>('report_query', { reportType, dateFrom, dateTo }),
  exportCsvOpts: (entity: string, path: string, delimiter?: string, bom?: boolean, includeHeader?: boolean) => invoke<void>('export_csv_opts', { entity, path, delimiter, bom, includeHeader }),
  importPreview: (path: string, maxRows?: number) => invoke<any>('import_preview', { path, maxRows }),
  importData: (mapping: any) => invoke<any>('import_data', { mapping }),
  exportWorkspace: (path: string) => invoke<any>('export_workspace', { path }),
  backupDefaultDir: () => invoke<string>('backup_default_dir'),
  backupRestoreCurrent: (backupPath: string) => invoke<string>('backup_restore_current', { backupPath }),
  dbIntegrityCheck: () => invoke<string>('db_integrity_check'),
  backupPrune: (destDir: string, keep: number) => invoke<number>('backup_prune', { destDir, keep }),
}
