import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

export default function Contacts() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ full_name: '', status: 'active' })

  const load = () => api.contactsList().then(setItems)
  useEffect(() => { load() }, [])

  const save = async () => {
    if (editing) await api.contactsUpdate(editing.id, form)
    else await api.contactsCreate(form)
    setOpen(false); setEditing(null); setForm({ full_name: '', status: 'active' }); load()
  }

  const del = async (id: string) => { if (confirm('Excluir contato?')) { await api.contactsDelete(id); load() } }

  return (
    <div>
      <PageHeader title="Contatos" action={<Button onClick={() => { setEditing(null); setForm({ full_name: '', status: 'active' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Novo</Button>} />
      {items.length === 0 ? <Empty text="Nenhum contato cadastrado." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10">
              <th className="py-2">Nome</th><th>Status</th><th>Origem</th><th>Cargo</th><th></th>
            </tr></thead>
            <tbody>
              {items.map(c => (
                <tr key={c.id} className="border-b border-white/5">
                  <td className="py-2">{c.full_name}</td>
                  <td>{c.status}</td>
                  <td>{c.origin || '-'}</td>
                  <td>{c.job_title || '-'}</td>
                  <td className="text-right">
                    <button onClick={() => { setEditing(c); setForm({ ...c }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                    <button onClick={() => del(c.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar contato' : 'Novo contato'}>
        <Input label="Nome completo" value={form.full_name || ''} onChange={(e: any) => setForm({ ...form, full_name: e.target.value })} />
        <Input label="Nome preferencial" value={form.preferred_name || ''} onChange={(e: any) => setForm({ ...form, preferred_name: e.target.value })} />
        <Input label="CPF" value={form.cpf || ''} onChange={(e: any) => setForm({ ...form, cpf: e.target.value })} />
        <Input label="Cargo" value={form.job_title || ''} onChange={(e: any) => setForm({ ...form, job_title: e.target.value })} />
        <Input label="Origem" value={form.origin || ''} onChange={(e: any) => setForm({ ...form, origin: e.target.value })} />
        <Input label="Segmento" value={form.segment || ''} onChange={(e: any) => setForm({ ...form, segment: e.target.value })} />
        <Select label="Status" value={form.status || 'active'} onChange={(e: any) => setForm({ ...form, status: e.target.value })}>
          <option value="active">Ativo</option>
          <option value="inactive">Inativo</option>
          <option value="archived">Arquivado</option>
        </Select>
        <Input label="Observações" value={form.notes || ''} onChange={(e: any) => setForm({ ...form, notes: e.target.value })} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
