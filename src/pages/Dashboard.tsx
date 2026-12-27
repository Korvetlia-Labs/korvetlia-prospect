import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { Card } from '../components/ui'
import { Users, Building2, Target, Briefcase, Calendar, CheckSquare } from 'lucide-react'

export default function Dashboard() {
  const [stats, setStats] = useState<any>(null)
  useEffect(() => { api.dashboardStats().then(setStats) }, [])
  if (!stats) return <div className="text-gray-400">Carregando...</div>
  const items = [
    { label: 'Contatos', value: stats.contacts_total, icon: Users },
    { label: 'Leads', value: stats.leads_total, icon: Target },
    { label: 'Leads novos', value: stats.leads_new, icon: Target },
    { label: 'Leads qualificados', value: stats.leads_qualified, icon: Target },
    { label: 'Empresas', value: stats.companies_total, icon: Building2 },
    { label: 'Oportunidades abertas', value: stats.opportunities_open, icon: Briefcase },
    { label: 'Ganhas', value: stats.opportunities_won, icon: Briefcase },
    { label: 'Perdidas', value: stats.opportunities_lost, icon: Briefcase },
    { label: 'Atividades pendentes', value: stats.activities_pending, icon: Calendar },
    { label: 'Atividades atrasadas', value: stats.activities_overdue, icon: Calendar },
    { label: 'Tarefas pendentes', value: stats.tasks_pending, icon: CheckSquare },
    { label: 'Tarefas atrasadas', value: stats.tasks_overdue, icon: CheckSquare },
  ]
  return (
    <div>
      <h1 className="text-2xl font-bold mb-6">Painel comercial</h1>
      <div className="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4 mb-6">
        {items.map((it, i) => (
          <Card key={i}>
            <div className="flex items-center justify-between">
              <div>
                <div className="text-xs text-gray-400">{it.label}</div>
                <div className="text-2xl font-bold mt-1">{it.value}</div>
              </div>
              <it.icon className="text-brand-cyan" size={22} />
            </div>
          </Card>
        ))}
      </div>
      <div className="grid md:grid-cols-2 gap-4">
        <Card>
          <div className="text-sm text-gray-400 mb-2">Valor do pipeline</div>
          <div className="text-3xl font-bold text-brand-cyan">R$ {stats.pipeline_value?.toLocaleString('pt-BR', { minimumFractionDigits: 2 })}</div>
        </Card>
        <Card>
          <div className="text-sm text-gray-400 mb-2">Valor ponderado</div>
          <div className="text-3xl font-bold text-brand-electric">R$ {stats.pipeline_weighted?.toLocaleString('pt-BR', { minimumFractionDigits: 2 })}</div>
        </Card>
        <Card>
          <div className="text-sm text-gray-400 mb-2">Negócios ganhos</div>
          <div className="text-3xl font-bold text-green-400">R$ {stats.won_value?.toLocaleString('pt-BR', { minimumFractionDigits: 2 })}</div>
        </Card>
        <Card>
          <div className="text-sm text-gray-400 mb-2">Taxa de conversão</div>
          <div className="text-3xl font-bold">{stats.conversion_rate?.toFixed(1)}%</div>
        </Card>
      </div>
    </div>
  )
}
