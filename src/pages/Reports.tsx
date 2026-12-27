import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Empty } from '../components/ui'
import { save } from '@tauri-apps/plugin-dialog'

const formats = [
  { label: 'CSV', ext: 'csv', fn: (e: string, p: string) => api.exportCsv(e, p) },
  { label: 'TSV', ext: 'tsv', fn: (e: string, p: string) => api.exportTsv(e, p) },
  { label: 'XLSX', ext: 'xlsx', fn: (e: string, p: string) => api.exportXlsx(e, p) },
  { label: 'ODS', ext: 'ods', fn: (e: string, p: string) => api.exportOds(e, p) },
  { label: 'JSON', ext: 'json', fn: (e: string, p: string) => api.exportJson(e, p) },
  { label: 'PDF', ext: 'pdf', fn: (e: string, p: string) => api.exportPdf(e, p) },
]

export default function Reports() {
  const [stats, setStats] = useState<any>(null)
  useEffect(() => { api.dashboardStats().then(setStats) }, [])
  const exportEntity = async (entity: string, fmt: typeof formats[0]) => {
    const path = await save({ defaultPath: `${entity}.${fmt.ext}`, filters: [{ name: fmt.label, extensions: [fmt.ext] }] })
    if (path) { await fmt.fn(entity, path as string); alert('Exportado: ' + path) }
  }
  return (
    <div>
      <PageHeader title="Relatórios e exportação" />
      <Card className="mb-4">
        <h2 className="font-semibold mb-3">Exportar dados</h2>
        <div className="space-y-3">
          {['contacts','companies','leads','opportunities','activities','tasks','products'].map(entity => (
            <div key={entity} className="flex items-center gap-2 flex-wrap">
              <span className="w-32 text-sm capitalize">{entity}</span>
              {formats.map(f => (
                <Button key={f.label} variant="secondary" onClick={() => exportEntity(entity, f)}>{f.label}</Button>
              ))}
            </div>
          ))}
        </div>
      </Card>
      <Card>
        <h2 className="font-semibold mb-3">Resumo</h2>
        {stats ? (
          <ul className="text-sm space-y-1">
            <li>Contatos: {stats.contacts_total}</li>
            <li>Empresas: {stats.companies_total}</li>
            <li>Leads: {stats.leads_total}</li>
            <li>Oportunidades abertas: {stats.opportunities_open}</li>
            <li>Valor pipeline: R$ {stats.pipeline_value?.toFixed(2)}</li>
          </ul>
        ) : <Empty text="Carregando..." />}
      </Card>
    </div>
  )
}
