import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { Card, Empty } from '../components/ui'
import { Users, Building2, Target, Briefcase, Calendar, CheckSquare } from 'lucide-react'
import ReactECharts from 'echarts-for-react'

const chartText = '#8792A6'

export default function Dashboard() {
  const [stats, setStats] = useState<any>(null)
  const [byOrigin, setByOrigin] = useState<any[]>([])
  const [byStage, setByStage] = useState<any[]>([])
  const [monthly, setMonthly] = useState<any[]>([])
  const [lossReasons, setLossReasons] = useState<any[]>([])

  useEffect(() => {
    api.dashboardStats().then(setStats)
    api.reportQuery('leads_by_origin').then(setByOrigin)
    api.reportQuery('opportunities_by_stage').then(setByStage)
    api.reportQuery('monthly_evolution').then(setMonthly)
    api.reportQuery('loss_reasons').then(setLossReasons)
  }, [])

  if (!stats) return <div className="text-slate-400">Carregando...</div>

  const items = [
    { label: 'Contatos', value: stats.contacts_total, icon: Users },
    { label: 'Leads', value: stats.leads_total, icon: Target },
    { label: 'Leads novos', value: stats.leads_new, icon: Target },
    { label: 'Leads qualificados', value: stats.leads_qualified, icon: Target },
    { label: 'Clientes ativos', value: stats.customers_active, icon: Users },
    { label: 'Empresas', value: stats.companies_total, icon: Building2 },
    { label: 'Oportunidades abertas', value: stats.opportunities_open, icon: Briefcase },
    { label: 'Ganhas', value: stats.opportunities_won, icon: Briefcase },
    { label: 'Perdidas', value: stats.opportunities_lost, icon: Briefcase },
    { label: 'Atividades pendentes', value: stats.activities_pending, icon: Calendar },
    { label: 'Atividades atrasadas', value: stats.activities_overdue, icon: Calendar },
    { label: 'Tarefas pendentes', value: stats.tasks_pending, icon: CheckSquare },
  ]

  const pie = (data: any[]) => data.map(d => ({ name: d.label, value: d.value }))
  const emptyOption = (title: string) => ({
    title: { text: title, left: 'center', textStyle: { color: chartText, fontSize: 13, fontWeight: 'normal' } },
  })

  const originOption = byOrigin.length ? {
    tooltip: { trigger: 'item' },
    legend: { bottom: 0, textStyle: { color: chartText } },
    series: [{ type: 'pie', radius: ['40%', '70%'], data: pie(byOrigin), label: { color: chartText } }],
  } : emptyOption('Sem dados de origem de leads')

  const stageOption = byStage.length ? {
    tooltip: { trigger: 'axis' },
    grid: { left: 40, right: 20, top: 30, bottom: 50 },
    xAxis: { type: 'category', data: byStage.map(s => s.label), axisLabel: { color: chartText, rotate: 20, fontSize: 10 }, axisLine: { lineStyle: { color: '#334155' } } },
    yAxis: { type: 'value', axisLabel: { color: chartText }, splitLine: { lineStyle: { color: 'rgba(148,163,184,.15)' } } },
    series: [
      { name: 'Valor', type: 'bar', data: byStage.map(s => s.value), itemStyle: { color: '#0866FF' } },
      { name: 'Ponderado', type: 'bar', data: byStage.map(s => s.weighted), itemStyle: { color: '#25D9FF' } },
    ],
    legend: { textStyle: { color: chartText }, top: 0 },
  } : emptyOption('Sem oportunidades para exibir por etapa')

  const monthlyOption = monthly.length ? {
    tooltip: { trigger: 'axis' },
    grid: { left: 50, right: 20, top: 30, bottom: 40 },
    xAxis: { type: 'category', data: monthly.map(m => m.month), axisLabel: { color: chartText, fontSize: 10 } },
    yAxis: { type: 'value', axisLabel: { color: chartText }, splitLine: { lineStyle: { color: 'rgba(148,163,184,.15)' } } },
    series: [
      { name: 'Negócios criados', type: 'line', smooth: true, data: monthly.map(m => m.count), itemStyle: { color: '#0866FF' } },
      { name: 'Ganhos (R$)', type: 'line', smooth: true, data: monthly.map(m => m.won_value), itemStyle: { color: '#25D9FF' } },
    ],
    legend: { textStyle: { color: chartText }, top: 0 },
  } : emptyOption('Sem evolução mensal registrada')

  const lossOption = lossReasons.length ? {
    tooltip: { trigger: 'item' },
    series: [{ type: 'pie', radius: '65%', data: pie(lossReasons), label: { color: chartText } }],
  } : emptyOption('Sem negócios perdidos registrados')

  return (
    <div>
      <h1 className="text-2xl font-bold mb-6">Painel comercial</h1>
      <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-3 md:gap-4 mb-6">
        {items.map((it, i) => (
          <Card key={i}>
            <div className="flex items-center justify-between">
              <div className="min-w-0">
                <div className="text-xs text-slate-500 dark:text-gray-400 truncate">{it.label}</div>
                <div className="text-2xl font-bold mt-1">{it.value}</div>
              </div>
              <it.icon className="text-brand-cyan shrink-0" size={22} />
            </div>
          </Card>
        ))}
      </div>
      <div className="grid md:grid-cols-2 gap-4 mb-4">
        <Card>
          <div className="text-sm text-slate-500 dark:text-gray-400 mb-2">Valor total do pipeline</div>
          <div className="text-3xl font-bold text-brand-cyan">R$ {stats.pipeline_value?.toLocaleString('pt-BR', { minimumFractionDigits: 2 })}</div>
        </Card>
        <Card>
          <div className="text-sm text-slate-500 dark:text-gray-400 mb-2">Valor ponderado do pipeline</div>
          <div className="text-3xl font-bold text-brand-electric">R$ {stats.pipeline_weighted?.toLocaleString('pt-BR', { minimumFractionDigits: 2 })}</div>
        </Card>
        <Card>
          <div className="text-sm text-slate-500 dark:text-gray-400 mb-2">Negócios ganhos (valor fechado)</div>
          <div className="text-3xl font-bold text-green-500">R$ {stats.won_value?.toLocaleString('pt-BR', { minimumFractionDigits: 2 })}</div>
        </Card>
        <Card>
          <div className="text-sm text-slate-500 dark:text-gray-400 mb-2">Taxa de conversão (ganhos / encerrados)</div>
          <div className="text-3xl font-bold">{stats.conversion_rate?.toFixed(1)}%</div>
        </Card>
      </div>
      <div className="grid lg:grid-cols-2 gap-4">
        <Card><ReactECharts option={stageOption} style={{ height: 280 }} /></Card>
        <Card><ReactECharts option={originOption} style={{ height: 280 }} /></Card>
        <Card><ReactECharts option={monthlyOption} style={{ height: 280 }} /></Card>
        <Card><ReactECharts option={lossOption} style={{ height: 280 }} /></Card>
      </div>
      {stats.contacts_total === 0 && <div className="mt-6"><Empty text="Comece cadastrando contatos, empresas e oportunidades para ver os indicadores reais aqui." /></div>}
    </div>
  )
}
