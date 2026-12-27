import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { save } from '@tauri-apps/plugin-dialog'
import ReactECharts from 'echarts-for-react'

const reportTypes = [
  ['leads_by_origin', 'Leads por origem'],
  ['leads_by_status', 'Leads por status'],
  ['leads_conversion', 'Conversão de leads'],
  ['opportunities_by_stage', 'Oportunidades por etapa'],
  ['opportunities_by_owner', 'Oportunidades por responsável'],
  ['won_opportunities', 'Oportunidades ganhas'],
  ['lost_opportunities', 'Oportunidades perdidas'],
  ['loss_reasons', 'Motivos de perda'],
  ['activities_by_period', 'Atividades por período'],
  ['activities_by_owner', 'Atividades por responsável'],
  ['followups_pending', 'Follow-ups pendentes'],
  ['followups_overdue', 'Follow-ups atrasados'],
  ['clients_active', 'Clientes ativos'],
  ['clients_inactive', 'Clientes inativos'],
  ['customers', 'Clientes (cadastro)'],
  ['monthly_evolution', 'Evolução mensal'],
  ['products_associated', 'Produtos associados a oportunidades'],
  ['proposals_issued', 'Propostas emitidas'],
]

const chartable = ['leads_by_origin', 'leads_by_status', 'opportunities_by_stage', 'opportunities_by_owner', 'loss_reasons', 'activities_by_period', 'activities_by_owner', 'monthly_evolution']
const entityLabels: Record<string, string> = {
  contacts: 'Contatos', companies: 'Empresas', leads: 'Leads', opportunities: 'Oportunidades',
  activities: 'Atividades', tasks: 'Tarefas', products: 'Produtos',
}

export default function Reports() {
  const [reportType, setReportType] = useState('leads_by_origin')
  const [dateFrom, setDateFrom] = useState('')
  const [dateTo, setDateTo] = useState('')
  const [rows, setRows] = useState<any[]>([])
  const [entity, setEntity] = useState('contacts')
  const [csvOpen, setCsvOpen] = useState(false)
  const [csv, setCsv] = useState({ delimiter: ',', bom: false, header: true })

  const run = () => api.reportQuery(reportType, dateFrom || undefined, dateTo || undefined).then(setRows)
  useEffect(() => { run() }, [reportType, dateFrom, dateTo])

  const exportEntity = async (fmt: string, ext: string, fn: (e: string, p: string) => Promise<void>) => {
    const path = await save({ defaultPath: `${entity}.${ext}`, filters: [{ name: fmt.toUpperCase(), extensions: [ext] }] })
    if (path) { await fn(entity, path as string); alert(`Exportado (${fmt}): ${path}`) }
  }
  const exportCsvOpts = async () => {
    const path = await save({ defaultPath: `${entity}.csv`, filters: [{ name: 'CSV', extensions: ['csv'] }] })
    if (path) { await api.exportCsvOpts(entity, path as string, csv.delimiter, csv.bom, csv.header); setCsvOpen(false); alert(`Exportado: ${path}`) }
  }
  const exportWorkspace = async () => {
    const path = await save({ defaultPath: 'korvetlia-prospect-workspace.zip', filters: [{ name: 'Pacote ZIP', extensions: ['zip'] }] })
    if (path) { await api.exportWorkspace(path as string); alert(`Workspace exportado: ${path}`) }
  }

  const columns = rows.length ? Object.keys(rows[0]) : []
  const isChartable = chartable.includes(reportType) && rows.length > 0 && rows.some(r => 'value' in r || 'count' in r)
  const chartData = rows.map(r => ({ name: String(r.label ?? r.month ?? ''), value: r.value ?? r.count ?? 0 }))
  const chartOption = reportType === 'monthly_evolution' ? {
    tooltip: { trigger: 'axis' },
    xAxis: { type: 'category', data: rows.map(r => r.month) },
    yAxis: { type: 'value' },
    series: [{ type: 'bar', data: rows.map(r => r.count), itemStyle: { color: '#0866FF' }, name: 'Negócios' }, { type: 'line', data: rows.map(r => r.won_value), itemStyle: { color: '#25D9FF' }, name: 'Ganhos (R$)' }],
    legend: { bottom: 0 },
  } : {
    tooltip: { trigger: 'item' },
    series: [{ type: 'pie', radius: ['35%', '70%'], data: chartData }],
  }

  return (
    <div>
      <PageHeader title="Relatórios" action={<Button variant="secondary" onClick={exportWorkspace}>Exportar workspace completo (ZIP)</Button>} />

      <Card className="mb-4">
        <div className="grid md:grid-cols-4 gap-3 items-end">
          <Select label="Relatório" value={reportType} onChange={(e: any) => setReportType(e.target.value)}>
            {reportTypes.map(([k, v]) => <option key={k} value={k}>{v}</option>)}
          </Select>
          <Input label="De (AAAA-MM-DD)" type="date" value={dateFrom} onChange={(e: any) => setDateFrom(e.target.value)} />
          <Input label="Até (AAAA-MM-DD)" type="date" value={dateTo} onChange={(e: any) => setDateTo(e.target.value)} />
          <div className="mb-3"><Button onClick={run}>Atualizar</Button></div>
        </div>
        <p className="text-xs text-slate-500 dark:text-gray-400">Os relatórios usam os dados reais do banco. O filtro de data compara com a data de criação do registro (oportunidades, leads, contatos, atividades); exceção: follow-ups atrasados usa a data/hora atual e propostas usa a data de emissão.</p>
      </Card>

      {isChartable && <Card className="mb-4"><ReactECharts option={chartOption} style={{ height: 300 }} /></Card>}

      <Card className="mb-4">
        {rows.length === 0 ? <Empty text="Nenhum resultado para este relatório/filtro." /> : (
          <div className="overflow-x-auto">
            <table className="w-full text-sm min-w-[480px]">
              <thead><tr className="text-left text-slate-500 dark:text-gray-400 border-b border-slate-200 dark:border-white/10">
                {columns.map(c => <th key={c} className="py-2 pr-4 capitalize">{c.replace(/_/g, ' ')}</th>)}
              </tr></thead>
              <tbody>{rows.map((r, i) => (
                <tr key={i} className="border-b border-slate-100 dark:border-white/5">
                  {columns.map(c => <td key={c} className="py-1.5 pr-4">{typeof r[c] === 'number' ? (Number.isInteger(r[c]) ? r[c] : r[c].toFixed(2)) : String(r[c] ?? '-')}</td>)}
                </tr>
              ))}</tbody>
            </table>
          </div>
        )}
      </Card>

      <Card>
        <h2 className="font-semibold mb-3">Exportar módulo</h2>
        <div className="grid md:grid-cols-[220px_1fr] gap-3 items-end">
          <Select label="Módulo" value={entity} onChange={(e: any) => setEntity(e.target.value)}>
            {Object.entries(entityLabels).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
          </Select>
          <div className="flex flex-wrap gap-2 mb-3">
            <Button variant="secondary" onClick={() => setCsvOpen(true)}>CSV (opções)</Button>
            <Button variant="secondary" onClick={() => exportEntity('TSV', 'tsv', api.exportTsv)}>TSV</Button>
            <Button variant="secondary" onClick={() => exportEntity('XLSX', 'xlsx', api.exportXlsx)}>XLSX</Button>
            <Button variant="secondary" onClick={() => exportEntity('ODS', 'ods', api.exportOds)}>ODS</Button>
            <Button variant="secondary" onClick={() => exportEntity('JSON', 'json', api.exportJson)}>JSON</Button>
            <Button variant="secondary" onClick={() => exportEntity('PDF', 'pdf', api.exportPdf)}>PDF</Button>
          </div>
        </div>
      </Card>

      <Modal open={csvOpen} onClose={() => setCsvOpen(false)} title={`Exportar CSV — ${entityLabels[entity]}`}>
        <Select label="Delimitador" value={csv.delimiter} onChange={(e: any) => setCsv({ ...csv, delimiter: e.target.value })}>
          <option value=",">Vírgula (,)</option>
          <option value=";">Ponto e vírgula (;)</option>
          <option value="|">Barra vertical (|)</option>
          <option value="&#9;">Tabulação</option>
        </Select>
        <label className="flex items-center gap-2 text-sm mb-2"><input type="checkbox" checked={csv.bom} onChange={(e: any) => setCsv({ ...csv, bom: e.target.checked })} /> Incluir BOM UTF-8 (compatibilidade Excel)</label>
        <label className="flex items-center gap-2 text-sm mb-3"><input type="checkbox" checked={csv.header} onChange={(e: any) => setCsv({ ...csv, header: e.target.checked })} /> Incluir cabeçalho</label>
        <p className="text-xs text-slate-500 dark:text-gray-400 mb-3">Codificação UTF-8. Aspas, separadores e quebras de linha são tratados conforme RFC 4180.</p>
        <div className="flex justify-end gap-2"><Button variant="ghost" onClick={() => setCsvOpen(false)}>Cancelar</Button><Button onClick={exportCsvOpts}>Exportar</Button></div>
      </Modal>
    </div>
  )
}
