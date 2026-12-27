import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Modal, Empty } from '../components/ui'
import { Plus } from 'lucide-react'

export default function Proposals() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState<any>({ number: '', status: 'draft', currency: 'BRL', subtotal: 0, discount: 0, total: 0 })
  const load = () => api.proposalsList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    await api.proposalsCreate(form)
    setOpen(false); setForm({ number: '', status: 'draft', currency: 'BRL', subtotal: 0, discount: 0, total: 0 }); load()
  }
  return (
    <div>
      <PageHeader title="Propostas" action={<Button onClick={() => setOpen(true)}><Plus size={16} className="inline mr-1" />Nova</Button>} />
      {items.length === 0 ? <Empty text="Nenhuma proposta cadastrada." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Número</th><th>Status</th><th>Total</th><th>Emissão</th></tr></thead>
            <tbody>{items.map(p => (
              <tr key={p.id} className="border-b border-white/5">
                <td className="py-2">{p.number}</td><td>{p.status}</td><td>R$ {p.total?.toFixed(2)}</td><td>{p.issue_date}</td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title="Nova proposta">
        <Input label="Número" value={form.number || ''} onChange={(e:any)=>setForm({...form, number: e.target.value})} />
        <Input label="Status" value={form.status || 'draft'} onChange={(e:any)=>setForm({...form, status: e.target.value})} />
        <Input label="Total" type="number" value={form.total ?? 0} onChange={(e:any)=>setForm({...form, total: Number(e.target.value)})} />
        <Input label="Observações" value={form.notes || ''} onChange={(e:any)=>setForm({...form, notes: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
