import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

export default function Products() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ name: '', currency: 'BRL', is_active: true })
  const load = () => api.productsList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    if (editing) await api.productsUpdate(editing.id, form)
    else await api.productsCreate(form)
    setOpen(false); setEditing(null); setForm({ name: '', currency: 'BRL', is_active: true }); load()
  }
  const del = async (id: string) => { if (confirm('Excluir produto?')) { await api.productsDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Produtos e serviços" action={<Button onClick={() => { setEditing(null); setForm({ name: '', currency: 'BRL', is_active: true }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Novo</Button>} />
      {items.length === 0 ? <Empty text="Nenhum produto cadastrado." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Nome</th><th>Código</th><th>SKU</th><th>Preço</th><th></th></tr></thead>
            <tbody>{items.map(p => (
              <tr key={p.id} className="border-b border-white/5">
                <td className="py-2">{p.name}</td><td>{p.code || '-'}</td><td>{p.sku || '-'}</td><td>{p.price ?? '-'}</td>
                <td className="text-right">
                  <button onClick={() => { setEditing(p); setForm({ ...p }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                  <button onClick={() => del(p.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                </td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar produto' : 'Novo produto'}>
        <Input label="Nome" value={form.name || ''} onChange={(e:any)=>setForm({...form, name: e.target.value})} />
        <Input label="Código" value={form.code || ''} onChange={(e:any)=>setForm({...form, code: e.target.value})} />
        <Input label="SKU" value={form.sku || ''} onChange={(e:any)=>setForm({...form, sku: e.target.value})} />
        <Input label="Categoria" value={form.category || ''} onChange={(e:any)=>setForm({...form, category: e.target.value})} />
        <Input label="Unidade" value={form.unit || ''} onChange={(e:any)=>setForm({...form, unit: e.target.value})} />
        <Input label="Preço" type="number" value={form.price ?? ''} onChange={(e:any)=>setForm({...form, price: e.target.value ? Number(e.target.value) : null})} />
        <Input label="Observações" value={form.notes || ''} onChange={(e:any)=>setForm({...form, notes: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
