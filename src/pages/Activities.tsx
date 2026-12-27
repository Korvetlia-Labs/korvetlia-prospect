import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

const types = ['call','email','message','whatsapp','meeting','visit','presentation','demo','proposal','followup','note','task','other']
const statuses = ['pending','done','cancelled']

export default function Activities() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ type: 'call', title: '', status: 'pending' })
  const load = () => api.activitiesList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    if (editing) await api.activitiesUpdate(editing.id, form)
    else await api.activitiesCreate(form)
    setOpen(false); setEditing(null); setForm({ type: 'call', title: '', status: 'pending' }); load()
  }
  const del = async (id: string) => { if (confirm('Excluir atividade?')) { await api.activitiesDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Atividades" action={<Button onClick={() => { setEditing(null); setForm({ type: 'call', title: '', status: 'pending' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Nova</Button>} />
      {items.length === 0 ? <Empty text="Nenhuma atividade cadastrada." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Tipo</th><th>Título</th><th>Status</th><th>Agendada</th><th></th></tr></thead>
            <tbody>{items.map(a => (
              <tr key={a.id} className="border-b border-white/5">
                <td className="py-2">{a.type}</td><td>{a.title}</td><td>{a.status}</td><td>{a.scheduled_at || '-'}</td>
                <td className="text-right">
                  <button onClick={() => { setEditing(a); setForm({ ...a }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                  <button onClick={() => del(a.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                </td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar atividade' : 'Nova atividade'}>
        <Select label="Tipo" value={form.type || 'call'} onChange={(e:any)=>setForm({...form, type: e.target.value})}>
          {types.map(t => <option key={t} value={t}>{t}</option>)}
        </Select>
        <Input label="Título" value={form.title || ''} onChange={(e:any)=>setForm({...form, title: e.target.value})} />
        <Select label="Status" value={form.status || 'pending'} onChange={(e:any)=>setForm({...form, status: e.target.value})}>
          {statuses.map(s => <option key={s} value={s}>{s}</option>)}
        </Select>
        <Input label="Agendada em" value={form.scheduled_at || ''} onChange={(e:any)=>setForm({...form, scheduled_at: e.target.value})} />
        <Input label="Duração (min)" type="number" value={form.duration_minutes ?? ''} onChange={(e:any)=>setForm({...form, duration_minutes: e.target.value ? Number(e.target.value) : null})} />
        <Input label="Resultado" value={form.result || ''} onChange={(e:any)=>setForm({...form, result: e.target.value})} />
        <Input label="Próxima ação" value={form.next_action || ''} onChange={(e:any)=>setForm({...form, next_action: e.target.value})} />
        <Input label="Observações" value={form.description || ''} onChange={(e:any)=>setForm({...form, description: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
