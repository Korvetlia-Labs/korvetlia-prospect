import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

const statuses = ['new', 'contacted', 'qualified', 'nurturing', 'converted', 'disqualified']
const labels: Record<string, string> = { new: 'Novo', contacted: 'Contatado', qualified: 'Qualificado', nurturing: 'Nutrição', converted: 'Convertido', disqualified: 'Desqualificado' }
const blank = { title: '', status: 'new', origin: '', owner: '', temperature: '', estimated_value: null as number | null, probability: null as number | null, next_step: '', notes: '' }

export default function Leads() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>(blank)
  const [view, setView] = useState<'table' | 'kanban'>('table')
  const [statusFilter, setStatusFilter] = useState('')

  const load = () => api.leadsList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    if (!form.title?.trim()) { alert('Título é obrigatório.'); return }
    if (editing) await api.leadsUpdate(editing.id, form)
    else await api.leadsCreate(form)
    setOpen(false); setEditing(null); setForm(blank); load()
  }
  const del = async (id: string) => { if (confirm('Excluir lead?')) { await api.leadsDelete(id); load() } }
  const changeStatus = async (l: any, status: string) => { await api.leadsUpdate(l.id, { ...l, status }); load() }

  const filtered = statusFilter ? items.filter(l => l.status === statusFilter) : items

  return (
    <div>
      <PageHeader title="Leads e prospecção" action={
        <div className="flex flex-wrap gap-2">
          <Button variant={view === 'table' ? 'primary' : 'secondary'} onClick={() => setView('table')}>Tabela</Button>
          <Button variant={view === 'kanban' ? 'primary' : 'secondary'} onClick={() => setView('kanban')}>Kanban</Button>
          <Button onClick={() => { setEditing(null); setForm(blank); setOpen(true) }}><Plus size={16} className="inline mr-1" />Novo</Button>
        </div>
      } />
      <div className="mb-4 max-w-xs">
        <Select label="Filtrar por status" value={statusFilter} onChange={(e: any) => setStatusFilter(e.target.value)}>
          <option value="">Todos</option>{statuses.map(s => <option key={s} value={s}>{labels[s]}</option>)}
        </Select>
      </div>
      {filtered.length === 0 ? <Empty text="Nenhum lead cadastrado." /> : view === 'table' ? (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm min-w-[620px]">
              <thead><tr className="text-left text-slate-500 dark:text-gray-400 border-b border-slate-200 dark:border-white/10">
                <th className="py-2">Título</th><th>Status</th><th>Origem</th><th>Responsável</th><th>Valor estimado</th><th></th>
              </tr></thead>
              <tbody>{filtered.map(l => (
                <tr key={l.id} className="border-b border-slate-100 dark:border-white/5">
                  <td className="py-2">{l.title}</td><td>{labels[l.status] || l.status}</td><td>{l.origin || '-'}</td><td>{l.owner || '-'}</td>
                  <td>{l.estimated_value != null ? `R$ ${Number(l.estimated_value).toFixed(2)}` : '-'}</td>
                  <td className="text-right whitespace-nowrap">
                    {l.status !== 'converted' && <Button variant="ghost" onClick={() => changeStatus(l, 'converted')}>Converter</Button>}
                    <button title="Editar" onClick={() => { setEditing(l); setForm({ ...l }); setOpen(true) }} className="text-slate-400 hover:text-brand-electric mx-2"><Pencil size={14} /></button>
                    <button title="Excluir" onClick={() => del(l.id)} className="text-slate-400 hover:text-red-500"><Trash2 size={14} /></button>
                  </td>
                </tr>
              ))}</tbody>
            </table>
          </div>
        </Card>
      ) : (
        <div className="flex gap-3 overflow-x-auto pb-3">
          {statuses.map(st => {
            const cards = filtered.filter(l => l.status === st)
            return (
              <div key={st} className="min-w-[220px] w-[220px] shrink-0 bg-slate-100 dark:bg-white/5 rounded-xl p-2">
                <div className="flex items-center justify-between px-1 py-1 mb-2"><span className="text-sm font-semibold">{labels[st]}</span><span className="text-xs text-slate-500">{cards.length}</span></div>
                <div className="space-y-2">
                  {cards.map(l => (
                    <div key={l.id} className="bg-white dark:bg-brand-navy border border-slate-200 dark:border-white/10 rounded-lg p-2">
                      <div className="text-sm font-medium">{l.title}</div>
                      <div className="text-xs text-brand-cyan">{l.origin || 'sem origem'}</div>
                      <select aria-label={`Mover lead ${l.title}`} value={l.status} onChange={e => changeStatus(l, e.target.value)} className="mt-1 w-full text-[11px] bg-slate-100 dark:bg-white/10 rounded px-1 py-0.5">
                        {statuses.map(s => <option key={s} value={s}>{labels[s]}</option>)}
                      </select>
                    </div>
                  ))}
                </div>
              </div>
            )
          })}
        </div>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar lead' : 'Novo lead'}>
        <Input label="Título *" value={form.title || ''} onChange={(e: any) => setForm({ ...form, title: e.target.value })} />
        <div className="grid md:grid-cols-2 gap-3">
          <Input label="Origem" value={form.origin || ''} onChange={(e: any) => setForm({ ...form, origin: e.target.value })} />
          <Input label="Campanha" value={form.campaign || ''} onChange={(e: any) => setForm({ ...form, campaign: e.target.value })} />
          <Input label="Responsável" value={form.owner || ''} onChange={(e: any) => setForm({ ...form, owner: e.target.value })} />
          <Select label="Status" value={form.status || 'new'} onChange={(e: any) => setForm({ ...form, status: e.target.value })}>
            {statuses.map(s => <option key={s} value={s}>{labels[s]}</option>)}
          </Select>
          <Input label="Temperatura (quente/morna/fria)" value={form.temperature || ''} onChange={(e: any) => setForm({ ...form, temperature: e.target.value })} />
          <Input label="Valor estimado (R$)" type="number" value={form.estimated_value ?? ''} onChange={(e: any) => setForm({ ...form, estimated_value: e.target.value ? Number(e.target.value) : null })} />
          <Input label="Probabilidade (%)" type="number" value={form.probability ?? ''} onChange={(e: any) => setForm({ ...form, probability: e.target.value ? Number(e.target.value) : null })} />
          <Input label="Próximo passo" value={form.next_step || ''} onChange={(e: any) => setForm({ ...form, next_step: e.target.value })} />
        </div>
        {form.status === 'disqualified' && <Input label="Motivo de desqualificação" value={form.disqualification_reason || ''} onChange={(e: any) => setForm({ ...form, disqualification_reason: e.target.value })} />}
        <Input label="Observações" value={form.notes || ''} onChange={(e: any) => setForm({ ...form, notes: e.target.value })} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
