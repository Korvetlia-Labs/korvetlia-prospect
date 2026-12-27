import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2 } from 'lucide-react'

export default function Opportunities() {
  const [items, setItems] = useState<any[]>([])
  const [pipelines, setPipelines] = useState<any[]>([])
  const [stages, setStages] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>({ title: '', pipeline_id: '', stage_id: '', estimated_value: 0, probability: 0, currency: 'BRL' })

  const load = async () => {
    const ps = await api.pipelinesList()
    setPipelines(ps)
    const opps = await api.opportunitiesList()
    setItems(opps)
    if (ps.length && !form.pipeline_id) {
      setForm((f: any) => ({ ...f, pipeline_id: ps[0].id }))
      const st = await api.stagesList(ps[0].id)
      setStages(st)
      if (st.length) setForm((f: any) => ({ ...f, stage_id: st[0].id }))
    }
  }
  useEffect(() => { load() }, [])

  const onPipelineChange = async (pid: string) => {
    setForm({ ...form, pipeline_id: pid })
    const st = await api.stagesList(pid)
    setStages(st)
    if (st.length) setForm((f: any) => ({ ...f, stage_id: st[0].id }))
  }

  const save = async () => {
    if (editing) await api.opportunitiesUpdate(editing.id, form)
    else await api.opportunitiesCreate(form)
    setOpen(false); setEditing(null); load()
  }
  const del = async (id: string) => { if (confirm('Excluir oportunidade?')) { await api.opportunitiesDelete(id); load() } }
  const move = async (id: string, stageId: string) => { await api.opportunitiesMove(id, stageId); load() }

  return (
    <div>
      <PageHeader title="Oportunidades" action={<Button onClick={() => { setEditing(null); setForm({ title: '', pipeline_id: pipelines[0]?.id || '', stage_id: stages[0]?.id || '', estimated_value: 0, probability: 0, currency: 'BRL' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Nova</Button>} />
      {items.length === 0 ? <Empty text="Nenhuma oportunidade cadastrada." /> : (
        <Card>
          <table className="w-full text-sm">
            <thead><tr className="text-left text-gray-400 border-b border-white/10"><th className="py-2">Título</th><th>Status</th><th>Valor</th><th>Prob.</th><th>Ponderado</th><th>Etapa</th><th></th></tr></thead>
            <tbody>{items.map(o => (
              <tr key={o.id} className="border-b border-white/5">
                <td className="py-2">{o.title}</td><td>{o.status}</td>
                <td>R$ {o.estimated_value?.toFixed(2)}</td><td>{o.probability}%</td><td>R$ {o.weighted_value?.toFixed(2)}</td>
                <td>
                  <select value={o.stage_id} onChange={e => move(o.id, e.target.value)} className="bg-white/5 border border-white/10 rounded px-2 py-1 text-xs">
                    {stages.filter(s=>s.pipeline_id===o.pipeline_id).map(s => <option key={s.id} value={s.id}>{s.name}</option>)}
                  </select>
                </td>
                <td className="text-right">
                  <button onClick={() => { setEditing(o); setForm({ ...o }); setOpen(true) }} className="text-gray-400 hover:text-white mr-2"><Pencil size={14} /></button>
                  <button onClick={() => del(o.id)} className="text-gray-400 hover:text-red-400"><Trash2 size={14} /></button>
                </td>
              </tr>
            ))}</tbody>
          </table>
        </Card>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar oportunidade' : 'Nova oportunidade'}>
        <Input label="Título" value={form.title || ''} onChange={(e:any)=>setForm({...form, title: e.target.value})} />
        <Select label="Pipeline" value={form.pipeline_id || ''} onChange={(e:any)=>onPipelineChange(e.target.value)}>
          {pipelines.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
        </Select>
        <Select label="Etapa" value={form.stage_id || ''} onChange={(e:any)=>setForm({...form, stage_id: e.target.value})}>
          {stages.map(s => <option key={s.id} value={s.id}>{s.name}</option>)}
        </Select>
        <Input label="Valor estimado" type="number" value={form.estimated_value ?? 0} onChange={(e:any)=>setForm({...form, estimated_value: Number(e.target.value)})} />
        <Input label="Probabilidade (%)" type="number" value={form.probability ?? 0} onChange={(e:any)=>setForm({...form, probability: Number(e.target.value)})} />
        <Input label="Previsão de fechamento" value={form.expected_close_date || ''} onChange={(e:any)=>setForm({...form, expected_close_date: e.target.value})} />
        <Input label="Concorrentes" value={form.competitors || ''} onChange={(e:any)=>setForm({...form, competitors: e.target.value})} />
        <Input label="Próxima ação" value={form.next_action || ''} onChange={(e:any)=>setForm({...form, next_action: e.target.value})} />
        <Input label="Observações" value={form.notes || ''} onChange={(e:any)=>setForm({...form, notes: e.target.value})} />
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
