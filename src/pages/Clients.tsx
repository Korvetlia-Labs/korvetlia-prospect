import { useEffect, useMemo, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Select, Empty, Input } from '../components/ui'

const statusLabels: Record<string, string> = {
  all: 'Todos',
  potential: 'Clientes potenciais',
  active: 'Clientes ativos',
  inactive: 'Clientes inativos',
  lost: 'Clientes perdidos',
  archived: 'Arquivados',
}

export default function Clients() {
  const [contacts, setContacts] = useState<any[]>([])
  const [status, setStatus] = useState('all')
  const [city, setCity] = useState('')

  useEffect(() => { api.contactsList().then(setContacts) }, [])

  const filtered = useMemo(() => {
    return contacts.filter(c => (status === 'all' || c.status === status))
      .filter(c => !city.trim() || (c.notes || '').toLowerCase().includes(city.trim().toLowerCase()))
  }, [contacts, status, city])

  const counts = useMemo(() => {
    const m: Record<string, number> = {}
    contacts.forEach(c => { m[c.status] = (m[c.status] || 0) + 1 })
    return m
  }, [contacts])

  return (
    <div>
      <PageHeader title="Carteira comercial" />
      <div className="grid grid-cols-2 md:grid-cols-5 gap-3 mb-4">
        {['active', 'inactive', 'potential', 'lost', 'archived'].map(s => (
          <Card key={s}>
            <div className="text-xs text-slate-500 dark:text-gray-400">{statusLabels[s]}</div>
            <div className="text-2xl font-bold mt-1">{counts[s] || 0}</div>
          </Card>
        ))}
      </div>
      <Card className="mb-4">
        <div className="grid md:grid-cols-2 gap-3">
          <Select label="Classificação" value={status} onChange={(e: any) => setStatus(e.target.value)}>
            {Object.entries(statusLabels).map(([k, v]) => <option key={k} value={k}>{v}</option>)}
          </Select>
          <Input label="Filtrar por observações/cidade" value={city} onChange={(e: any) => setCity(e.target.value)} placeholder="Ex.: São Paulo" />
        </div>
      </Card>
      {filtered.length === 0 ? <Empty text="Nenhum cliente encontrado para os filtros selecionados." /> : (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm min-w-[560px]">
              <thead><tr className="text-left text-slate-500 dark:text-gray-400 border-b border-slate-200 dark:border-white/10">
                <th className="py-2">Nome</th><th>Classificação</th><th>Origem</th><th>Segmento</th><th>Próximo contato</th>
              </tr></thead>
              <tbody>
                {filtered.map(c => (
                  <tr key={c.id} className="border-b border-slate-100 dark:border-white/5">
                    <td className="py-2 font-medium">{c.full_name}</td>
                    <td>{statusLabels[c.status] || c.status}</td>
                    <td>{c.origin || '-'}</td>
                    <td>{c.segment || '-'}</td>
                    <td>{c.next_contact_at ? String(c.next_contact_at).slice(0, 10) : '-'}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      )}
    </div>
  )
}
