import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

export default function Companies() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ legal_name: '', status: 'active' })
  const load = () => api.companiesList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    if (editing) await api.companiesUpdate(editing.id, form)
    else await api.companiesCreate(form)
    setOpen(false); setEditing(null); setForm({ legal_name: '', status: 'active' }); load()
  }
  const del = async (id: string) => { if (confirm('Excluir empresa?')) { await api.companiesDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Empresas" action={<Button onClick={() => { setEditing(null); setForm({ legal_name: '', status: 'active' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Nova</Button>} />
      {items.length === 0 ? <Empty text="Nenhuma empresa cadastrada." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Razão social</th><th>Fantasia</th><th>CNPJ</th><th>Cidade</th><th>Status</th><th></th></tr></thead>
            <tbody>{items.map(c => (
              <tr key={c.id} className="border-b border-white/5">
                <td className="py-2">{c.legal_name}</td><td>{c.trade_name || '-'}</td><td>{c.cnpj || '-'}</td><td>{c.city || '-'}</td><td>{c.status}</td>
                <td className="text-right">
                  <button onClick={() => { setEditing(c); setForm({ ...c }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                  <button onClick={() => del(c.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                </td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar empresa' : 'Nova empresa'}>
        <Input label="Razão social" value={form.legal_name || ''} onChange={(e:any)=>setForm({...form, legal_name: e.target.value})} />
        <Input label="Nome fantasia" value={form.trade_name || ''} onChange={(e:any)=>setForm({...form, trade_name: e.target.value})} />
        <Input label="CNPJ" value={form.cnpj || ''} onChange={(e:any)=>setForm({...form, cnpj: e.target.value})} />
        <Input label="Segmento" value={form.segment || ''} onChange={(e:any)=>setForm({...form, segment: e.target.value})} />
        <Input label="Cidade" value={form.city || ''} onChange={(e:any)=>setForm({...form, city: e.target.value})} />
        <Input label="Estado" value={form.state || ''} onChange={(e:any)=>setForm({...form, state: e.target.value})} />
        <Input label="Telefone" value={form.phone || ''} onChange={(e:any)=>setForm({...form, phone: e.target.value})} />
        <Input label="E-mail" value={form.email || ''} onChange={(e:any)=>setForm({...form, email: e.target.value})} />
        <Select label="Status" value={form.status || 'active'} onChange={(e:any)=>setForm({...form, status: e.target.value})}>
          <option value="active">Ativo</option><option value="inactive">Inativo</option><option value="archived">Arquivado</option>
        </Select>
        <Input label="Observações" value={form.notes || ''} onChange={(e:any)=>setForm({...form, notes: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
