import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Empty } from '../components/ui'
import { save } from '@tauri-apps/plugin-dialog'
import { writeTextFile } from '@tauri-apps/plugin-fs'

export default function Reports() {
  const [stats, setStats] = useState<any>(null)
  useEffect(() => { api.dashboardStats().then(setStats) }, [])
  const exportEntity = async (entity: string) => {
    const path = await save({ defaultPath: `${entity}.csv`, filters: [{ name: 'CSV', extensions: ['csv'] }] })
    if (path) { await api.exportCsv(entity, path as string); alert('Exportado: ' + path) }
  }
  return (
    <div>
      <PageHeader title="Relatórios e exportação" />
      <Card className="mb-4">
        <h2 className="font-semibold mb-3">Exportar dados (CSV)</h2>
        <div className="flex flex-wrap gap-2">
          {['contacts','companies','leads','opportunities','activities','tasks','products'].map(e => (
            <Button key={e} variant="secondary" onClick={() => exportEntity(e)}>{e}</Button>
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
