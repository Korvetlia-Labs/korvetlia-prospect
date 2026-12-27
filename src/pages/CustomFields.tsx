import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Trash2 } from 'lucide-react'

const types = ['text', 'number', 'date', 'currency', 'boolean', 'select']
const entities = ['contact', 'company', 'lead', 'opportunity', 'activity', 'task', 'product', 'proposal']

export default function CustomFields() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState<any>({ entity_type: 'contact', name: '', field_type: 'text', options: '', required: false })
  const load = () => api.customFieldsList().then(setItems)
  useEffect(() => { load() }, [])
  const save = async () => {
    await api.customFieldsCreate({ ...form, options: form.options || null })
    setOpen(false); setForm({ entity_type: 'contact', name: '', field_type: 'text', options: '', required: false }); load()
  }
  const del = async (id: string) => { if (confirm('Excluir campo personalizado? Os valores associados serão removidos.')) { await api.customFieldsDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Campos personalizados" action={<Button onClick={() => setOpen(true)}><Plus size={16} className="inline mr-1" />Novo campo</Button>} />
      {items.length === 0 ? <Empty text="Nenhum campo personalizado cadastrado." /> : (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm min-w-[480px]">
              <thead><tr className="text-left text-slate-500 dark:text-gray-400 border-b border-slate-200 dark:border-white/10"><th className="py-2">Entidade</th><th>Nome</th><th>Tipo</th><th>Obrigatório</th><th>Opções</th><th></th></tr></thead>
              <tbody>{items.map(f => (
                <tr key={f.id} className="border-b border-slate-100 dark:border-white/5">
                  <td className="py-2">{f.entity_type}</td><td>{f.name}</td><td>{f.field_type}</td><td>{f.required ? 'Sim' : 'Não'}</td><td>{f.options || '-'}</td>
                  <td className="text-right"><button onClick={() => del(f.id)} aria-label="Excluir campo" className="text-slate-400 hover:text-red-400"><Trash2 size={14} /></button></td>
                </tr>
              ))}</tbody>
            </table>
          </div>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title="Novo campo personalizado">
        <Select label="Entidade" value={form.entity_type} onChange={(e: any) => setForm({ ...form, entity_type: e.target.value })}>
          {entities.map(e => <option key={e} value={e}>{e}</option>)}
        </Select>
        <Input label="Nome" value={form.name} onChange={(e: any) => setForm({ ...form, name: e.target.value })} />
        <Select label="Tipo" value={form.field_type} onChange={(e: any) => setForm({ ...form, field_type: e.target.value })}>
          {types.map(t => <option key={t} value={t}>{t}</option>)}
        </Select>
        <Input label="Opções (separadas por vírgula, para listas)" value={form.options} onChange={(e: any) => setForm({ ...form, options: e.target.value })} />
        <label className="flex items-center gap-2 text-sm mb-3"><input type="checkbox" checked={!!form.required} onChange={(e: any) => setForm({ ...form, required: e.target.checked })} /> Campo obrigatório</label>
        <div className="flex justify-end gap-2"><Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button><Button onClick={save}>Salvar</Button></div>
      </Modal>
    </div>
  )
}
