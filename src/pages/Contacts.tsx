import { useEffect, useMemo, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2, Copy } from 'lucide-react'

const blank = { full_name: '', status: 'active', email: '', phone: '', tagsText: '' }

export default function Contacts() {
  const [items, setItems] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>(blank)
  const [q, setQ] = useState('')
  const [statusFilter, setStatusFilter] = useState('')
  const [dups, setDups] = useState<any[] | null>(null)

  const load = () => api.contactsList().then(setItems)
  useEffect(() => { load() }, [])

  const filtered = useMemo(() => items.filter(c => {
    const s = q.trim().toLowerCase()
    const matchesQ = !s || c.full_name.toLowerCase().includes(s) || (c.cpf || '').toLowerCase().includes(s) || (c.origin || '').toLowerCase().includes(s) || (c.methods || []).some((m: any) => m.value.toLowerCase().includes(s))
    return matchesQ && (!statusFilter || c.status === statusFilter)
  }), [items, q, statusFilter])

  const openNew = () => { setEditing(null); setForm(blank); setOpen(true) }
  const openEdit = (c: any) => {
    setEditing(c)
    const email = c.methods?.find((m: any) => m.kind === 'email')?.value || ''
    const phone = c.methods?.find((m: any) => m.kind === 'phone')?.value || ''
    setForm({ ...c, email, phone, tagsText: (c.tags || []).join(', ') })
    setOpen(true)
  }

  const save = async () => {
    if (!form.full_name?.trim()) { alert('Nome completo é obrigatório.'); return }
    const methods: any[] = []
    if (form.email?.trim()) methods.push({ kind: 'email', value: form.email.trim(), is_primary: true })
    if (form.phone?.trim()) methods.push({ kind: 'phone', value: form.phone.trim(), is_primary: true })
    const tags = (form.tagsText || '').split(',').map((t: string) => t.trim()).filter(Boolean)
    const payload: any = { ...form, methods, tags }
    if (editing) await api.contactsUpdate(editing.id, payload)
    else await api.contactsCreate(payload)
    setOpen(false); setEditing(null); setForm(blank); load()
  }
  const del = async (id: string) => { if (confirm('Excluir contato? Esta ação remove também os métodos de contato e vínculos de etiqueta.')) { await api.contactsDelete(id); load() } }
  const checkDuplicates = async () => setDups(await api.contactsDuplicates())

  return (
    <div>
      <PageHeader title="Contatos" action={
        <div className="flex flex-wrap gap-2">
          <Button variant="secondary" onClick={checkDuplicates}><Copy size={14} className="inline mr-1" />Duplicidades</Button>
          <Button onClick={openNew}><Plus size={16} className="inline mr-1" />Novo</Button>
        </div>
      } />
      <Card className="mb-4">
        <div className="grid md:grid-cols-2 gap-3">
          <Input label="Pesquisar" value={q} onChange={(e: any) => setQ(e.target.value)} placeholder="Nome, CPF, e-mail, telefone, origem" />
          <Select label="Status" value={statusFilter} onChange={(e: any) => setStatusFilter(e.target.value)}>
            <option value="">Todos</option><option value="active">Ativo</option><option value="inactive">Inativo</option><option value="potential">Potencial</option><option value="lost">Perdido</option><option value="archived">Arquivado</option>
          </Select>
        </div>
      </Card>
      {filtered.length === 0 ? <Empty text="Nenhum contato encontrado." /> : (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm min-w-[640px]">
              <thead><tr className="text-left text-slate-500 dark:text-gray-400 border-b border-slate-200 dark:text-white/10">
                <th className="py-2">Nome</th><th>Status</th><th>Contato</th><th>Origem</th><th>Etiquetas</th><th></th>
              </tr></thead>
              <tbody>
                {filtered.map(c => (
                  <tr key={c.id} className="border-b border-slate-100 dark:border-white/5">
                    <td className="py-2 font-medium">{c.full_name}{c.preferred_name ? ` (${c.preferred_name})` : ''}</td>
                    <td>{c.status}</td>
                    <td className="text-xs">{(c.methods || []).map((m: any) => m.value).join(' · ') || '-'}</td>
                    <td>{c.origin || '-'}</td>
                    <td className="text-xs">{(c.tags || []).join(', ') || '-'}</td>
                    <td className="text-right whitespace-nowrap">
                      <button title="Editar" onClick={() => openEdit(c)} className="text-slate-400 hover:text-brand-electric mr-2"><Pencil size={14} /></button>
                      <button title="Excluir" onClick={() => del(c.id)} className="text-slate-400 hover:text-red-500"><Trash2 size={14} /></button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar contato' : 'Novo contato'}>
        <Input label="Nome completo *" value={form.full_name || ''} onChange={(e: any) => setForm({ ...form, full_name: e.target.value })} />
        <Input label="Nome preferencial" value={form.preferred_name || ''} onChange={(e: any) => setForm({ ...form, preferred_name: e.target.value })} />
        <Input label="CPF (opcional)" value={form.cpf || ''} onChange={(e: any) => setForm({ ...form, cpf: e.target.value })} />
        <Input label="Cargo" value={form.job_title || ''} onChange={(e: any) => setForm({ ...form, job_title: e.target.value })} />
        <div className="grid md:grid-cols-2 gap-3">
          <Input label="E-mail" type="email" value={form.email || ''} onChange={(e: any) => setForm({ ...form, email: e.target.value })} />
          <Input label="Telefone / WhatsApp" value={form.phone || ''} onChange={(e: any) => setForm({ ...form, phone: e.target.value })} />
        </div>
        <div className="grid md:grid-cols-2 gap-3">
          <Input label="Origem" value={form.origin || ''} onChange={(e: any) => setForm({ ...form, origin: e.target.value })} />
          <Input label="Segmento" value={form.segment || ''} onChange={(e: any) => setForm({ ...form, segment: e.target.value })} />
        </div>
        <Select label="Status" value={form.status || 'active'} onChange={(e: any) => setForm({ ...form, status: e.target.value })}>
          <option value="active">Ativo</option><option value="inactive">Inativo</option><option value="potential">Potencial</option><option value="lost">Perdido</option><option value="archived">Arquivado</option>
        </Select>
        <Input label="Etiquetas (separadas por vírgula)" value={form.tagsText || ''} onChange={(e: any) => setForm({ ...form, tagsText: e.target.value })} />
        <Input label="Próximo contato (AAAA-MM-DD)" type="date" value={form.next_contact_at ? String(form.next_contact_at).slice(0, 10) : ''} onChange={(e: any) => setForm({ ...form, next_contact_at: e.target.value || null })} />
        <Input label="Observações" value={form.notes || ''} onChange={(e: any) => setForm({ ...form, notes: e.target.value })} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
      <Modal open={!!dups} onClose={() => setDups(null)} title="Possíveis duplicidades">
        {dups && dups.length === 0 ? <Empty text="Nenhuma duplicidade encontrada por CPF, e-mail ou telefone." /> : (
          <ul className="space-y-2 text-sm">
            {(dups || []).map((d, i) => (
              <li key={i} className="p-2 rounded-lg bg-slate-100 dark:bg-white/5">
                <div className="text-xs uppercase text-slate-500 dark:text-gray-400">{d.criterion}: {d.value}</div>
                <div>{d.names}</div>
              </li>
            ))}
          </ul>
        )}
      </Modal>
    </div>
  )
}
