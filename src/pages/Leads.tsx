import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

const statuses = ['new','contacted','qualified','nurturing','converted','disqualified']

export default function Leads() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ title: '', status: 'new' })
  const load = () => api.leadsList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    if (editing) await api.leadsUpdate(editing.id, form)
    else await api.leadsCreate(form)
    setOpen(false); setEditing(null); setForm({ title: '', status: 'new' }); load()
  }
  const del = async (id: string) => { if (confirm('Excluir lead?')) { await api.leadsDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Leads" action={<Button onClick={() => { setEditing(null); setForm({ title: '', status: 'new' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Novo</Button>} />
      {items.length === 0 ? <Empty text="Nenhum lead cadastrado." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Título</th><th>Status</th><th>Origem</th><th>Valor estimado</th><th></th></tr></thead>
            <tbody>{items.map(l => (
              <tr key={l.id} className="border-b border-white/5">
                <td className="py-2">{l.title}</td><td>{l.status}</td><td>{l.origin || '-'}</td><td>{l.estimated_value ?? '-'}</td>
                <td className="text-right">
                  <button onClick={() => { setEditing(l); setForm({ ...l }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                  <button onClick={() => del(l.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                </td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar lead' : 'Novo lead'}>
        <Input label="Título" value={form.title || ''} onChange={(e:any)=>setForm({...form, title: e.target.value})} />
        <Input label="Origem" value={form.origin || ''} onChange={(e:any)=>setForm({...form, origin: e.target.value})} />
        <Input label="Campanha" value={form.campaign || ''} onChange={(e:any)=>setForm({...form, campaign: e.target.value})} />
        <Select label="Status" value={form.status || 'new'} onChange={(e:any)=>setForm({...form, status: e.target.value})}>
          {statuses.map(s => <option key={s} value={s}>{s}</option>)}
        </Select>
        <Input label="Temperatura" value={form.temperature || ''} onChange={(e:any)=>setForm({...form, temperature: e.target.value})} />
        <Input label="Valor estimado" type="number" value={form.estimated_value ?? ''} onChange={(e:any)=>setForm({...form, estimated_value: e.target.value ? Number(e.target.value) : null})} />
        <Input label="Probabilidade (%)" type="number" value={form.probability ?? ''} onChange={(e:any)=>setForm({...form, probability: e.target.value ? Number(e.target.value) : null})} />
        <Input label="Próximo passo" value={form.next_step || ''} onChange={(e:any)=>setForm({...form, next_step: e.target.value})} />
        <Input label="Observações" value={form.notes || ''} onChange={(e:any)=>setForm({...form, notes: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
