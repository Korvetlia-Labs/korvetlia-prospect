import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

export default function Tasks() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ title: '', priority: 'medium', status: 'pending' })
  const load = () => api.tasksList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    if (editing) await api.tasksUpdate(editing.id, form)
    else await api.tasksCreate(form)
    setOpen(false); setEditing(null); setForm({ title: '', priority: 'medium', status: 'pending' }); load()
  }
  const del = async (id: string) => { if (confirm('Excluir tarefa?')) { await api.tasksDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Tarefas" action={<Button onClick={() => { setEditing(null); setForm({ title: '', priority: 'medium', status: 'pending' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Nova</Button>} />
      {items.length === 0 ? <Empty text="Nenhuma tarefa cadastrada." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Título</th><th>Prioridade</th><th>Status</th><th>Prazo</th><th></th></tr></thead>
            <tbody>{items.map(t => (
              <tr key={t.id} className="border-b border-white/5">
                <td className="py-2">{t.title}</td><td>{t.priority}</td><td>{t.status}</td><td>{t.due_at || '-'}</td>
                <td className="text-right">
                  <button onClick={() => { setEditing(t); setForm({ ...t }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                  <button onClick={() => del(t.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                </td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar tarefa' : 'Nova tarefa'}>
        <Input label="Título" value={form.title || ''} onChange={(e:any)=>setForm({...form, title: e.target.value})} />
        <Select label="Prioridade" value={form.priority || 'medium'} onChange={(e:any)=>setForm({...form, priority: e.target.value})}>
          <option value="low">Baixa</option><option value="medium">Média</option><option value="high">Alta</option><option value="urgent">Urgente</option>
        </Select>
        <Select label="Status" value={form.status || 'pending'} onChange={(e:any)=>setForm({...form, status: e.target.value})}>
          <option value="pending">Pendente</option><option value="done">Concluída</option><option value="cancelled">Cancelada</option>
        </Select>
        <Input label="Prazo" value={form.due_at || ''} onChange={(e:any)=>setForm({...form, due_at: e.target.value})} />
        <Input label="Observações" value={form.description || ''} onChange={(e:any)=>setForm({...form, description: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
