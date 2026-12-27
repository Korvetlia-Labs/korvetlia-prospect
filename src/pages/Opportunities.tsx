import { useEffect, useMemo, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { Plus, Pencil, Trash2, Copy, CheckCircle2, XCircle } from 'lucide-react'

const emptyForm = { title: '', pipeline_id: '', stage_id: '', estimated_value: 0, probability: 0, currency: 'BRL' }

export default function Opportunities() {
  const [items, setItems] = useState<any[]>([])
  const [pipelines, setPipelines] = useState<any[]>([])
  const [stages, setStages] = useState<any[]>([])
  const [view, setView] = useState<'table' | 'kanban'>('table')
  const [open, setOpen] = useState(false)
  const [editing, setEditing] = useState<any>(null)
  const [form, setForm] = useState<any>(emptyForm)
  const [pipelineFilter, setPipelineFilter] = useState('')

  const load = async () => {
    await api.pipelineEnsureDefault()
    const ps = await api.pipelinesList()
    setPipelines(ps)
    const pid = pipelineFilter || ps[0]?.id
    const st = pid ? await api.stagesList(pid) : []
    setStages(st)
    const opps = await api.opportunitiesList()
    setItems(opps)
    setForm((f: any) => f.pipeline_id ? f : ({ ...f, pipeline_id: ps[0]?.id || '', stage_id: st[0]?.id || '' }))
  }
  useEffect(() => { load() }, [pipelineFilter])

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
  const setStatus = async (o: any, status: string) => {
    // Move to Ganho/Perdido stage when available, otherwise just set status
    const stagesOfPipeline = stages.filter(s => s.pipeline_id === o.pipeline_id)
    const target = stagesOfPipeline.find(s => (status === 'won' ? /ganho/i.test(s.name) : /perdid/i.test(s.name)))
    const stageId = target?.id || o.stage_id
    await api.opportunitiesMove(o.id, stageId, status)
    load()
  }
  const duplicate = async (o: any) => {
    await api.opportunitiesCreate({
      title: `${o.title} (cópia)`, contact_id: o.contact_id, company_id: o.company_id, pipeline_id: o.pipeline_id,
      stage_id: o.stage_id, estimated_value: o.estimated_value, currency: o.currency, probability: o.probability,
      owner: o.owner, origin: o.origin, expected_close_date: o.expected_close_date, competitors: o.competitors, next_action: o.next_action, notes: o.notes,
    })
    load()
  }

  const filtered = useMemo(() => pipelineFilter ? items.filter(o => o.pipeline_id === pipelineFilter) : items, [items, pipelineFilter])
  const stagesFor = (o: any) => stages.filter(s => s.pipeline_id === o.pipeline_id)
  const stageName = (id: string) => stages.find(s => s.id === id)?.name || '—'

  const onDrop = async (e: React.DragEvent, stageId: string, pipelineId: string) => {
    e.preventDefault()
    const id = e.dataTransfer.getData('text/plain')
    const o = items.find(x => x.id === id)
    if (o && o.stage_id !== stageId) await move(id, stageId)
  }

  return (
    <div>
      <PageHeader title="Oportunidades" action={
        <div className="flex flex-wrap gap-2">
          <Button variant={view === 'table' ? 'primary' : 'secondary'} onClick={() => setView('table')}>Tabela</Button>
          <Button variant={view === 'kanban' ? 'primary' : 'secondary'} onClick={() => setView('kanban')}>Kanban</Button>
          <Button onClick={() => { setEditing(null); setForm({ ...emptyForm, pipeline_id: pipelines[0]?.id || '', stage_id: stages[0]?.id || '' }); setOpen(true) }}><Plus size={16} className="inline mr-1" />Nova</Button>
        </div>
      } />
      <div className="mb-4 max-w-xs">
        <Select label="Filtrar por funil" value={pipelineFilter} onChange={(e: any) => setPipelineFilter(e.target.value)}>
          <option value="">Todos os funis</option>
          {pipelines.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
        </Select>
      </div>

      {filtered.length === 0 ? <Empty text="Nenhuma oportunidade cadastrada." /> : view === 'table' ? (
        <Card>
          <div className="overflow-x-auto">
            <table className="w-full text-sm min-w-[760px]">
              <thead><tr className="text-left text-slate-500 dark:text-gray-400 border-b border-slate-200 dark:border-white/10">
                <th className="py-2">Título</th><th>Status</th><th>Valor</th><th>Prob.</th><th>Ponderado</th><th>Etapa</th><th></th>
              </tr></thead>
              <tbody>{filtered.map(o => (
                <tr key={o.id} className="border-b border-slate-100 dark:border-white/5">
                  <td className="py-2">{o.title}</td>
                  <td><span className={`text-xs px-2 py-0.5 rounded-full ${o.status === 'won' ? 'bg-green-500/20 text-green-500' : o.status === 'lost' ? 'bg-red-500/20 text-red-400' : 'bg-blue-500/20 text-blue-400'}`}>{o.status}</span></td>
                  <td>R$ {o.estimated_value?.toFixed(2)}</td><td>{o.probability}%</td><td>R$ {o.weighted_value?.toFixed(2)}</td>
                  <td>
                    <select aria-label={`Etapa de ${o.title}`} value={o.stage_id} onChange={e => move(o.id, e.target.value)} className="bg-slate-100 dark:bg-white/10 border border-slate-300 dark:border-white/10 rounded px-2 py-1 text-xs">
                      {stagesFor(o).map(s => <option key={s.id} value={s.id}>{s.name}</option>)}
                    </select>
                  </td>
                  <td className="text-right whitespace-nowrap">
                    <button title="Marcar como ganho" onClick={() => setStatus(o, 'won')} className="text-slate-400 hover:text-green-500 mr-2"><CheckCircle2 size={14} /></button>
                    <button title="Marcar como perdido" onClick={() => setStatus(o, 'lost')} className="text-slate-400 hover:text-red-400 mr-2"><XCircle size={14} /></button>
                    <button title="Duplicar" onClick={() => duplicate(o)} className="text-slate-400 hover:text-white mr-2"><Copy size={14} /></button>
                    <button title="Editar" onClick={() => { setEditing(o); setForm({ ...o }); setOpen(true) }} className="text-slate-400 hover:text-white mr-2"><Pencil size={14} /></button>
                    <button title="Excluir" onClick={() => del(o.id)} className="text-slate-400 hover:text-red-400"><Trash2 size={14} /></button>
                  </td>
                </tr>
              ))}</tbody>
            </table>
          </div>
        </Card>
      ) : (
        <div className="flex gap-3 overflow-x-auto pb-3">
          {stages.map(s => {
            const cards = filtered.filter(o => o.stage_id === s.id)
            return (
              <div key={s.id} className="min-w-[240px] w-[240px] shrink-0 bg-slate-100 dark:bg-white/5 rounded-xl p-2"
                onDragOver={e => e.preventDefault()} onDrop={e => onDrop(e, s.id, s.pipeline_id)}>
                <div className="flex items-center justify-between px-1 py-1 mb-2">
                  <span className="text-sm font-semibold">{s.name}</span>
                  <span className="text-xs text-slate-500 dark:text-gray-400">{cards.length}</span>
                </div>
                <div className="space-y-2">
                  {cards.map(o => (
                    <div key={o.id} draggable onDragStart={e => e.dataTransfer.setData('text/plain', o.id)}
                      className="bg-white dark:bg-brand-navy border border-slate-200 dark:border-white/10 rounded-lg p-2 cursor-grab active:cursor-grabbing">
                      <div className="text-sm font-medium">{o.title}</div>
                      <div className="text-xs text-brand-cyan">R$ {o.estimated_value?.toFixed(2)} · {o.probability}%</div>
                      <div className="flex items-center justify-between mt-1">
                        <span className="text-[10px] uppercase text-slate-400">{o.status}</span>
                        <select aria-label={`Mover ${o.title} para outra etapa`} value={o.stage_id} onChange={e => move(o.id, e.target.value)} className="text-[10px] bg-slate-100 dark:bg-white/10 rounded px-1 max-w-[100px]">
                          {stagesFor(o).map(st => <option key={st.id} value={st.id}>{st.name}</option>)}
                        </select>
                      </div>
                    </div>
                  ))}
                </div>
              </div>
            )
          })}
        </div>
      )}

      <Modal open={open} onClose={() => setOpen(false)} title={editing ? 'Editar oportunidade' : 'Nova oportunidade'}>
        <Input label="Título" value={form.title || ''} onChange={(e: any) => setForm({ ...form, title: e.target.value })} />
        <Select label="Pipeline" value={form.pipeline_id || ''} onChange={(e: any) => onPipelineChange(e.target.value)}>
          {pipelines.map(p => <option key={p.id} value={p.id}>{p.name}</option>)}
        </Select>
        <Select label="Etapa" value={form.stage_id || ''} onChange={(e: any) => setForm({ ...form, stage_id: e.target.value })}>
          {stages.filter(s => s.pipeline_id === form.pipeline_id).map(s => <option key={s.id} value={s.id}>{s.name} ({s.probability}%)</option>)}
        </Select>
        <div className="grid grid-cols-2 gap-3">
          <Input label="Valor estimado (R$)" type="number" value={form.estimated_value ?? 0} onChange={(e: any) => setForm({ ...form, estimated_value: Number(e.target.value) })} />
          <Input label="Probabilidade (%)" type="number" value={form.probability ?? 0} onChange={(e: any) => setForm({ ...form, probability: Number(e.target.value) })} />
        </div>
        <Input label="Previsão de fechamento" type="date" value={form.expected_close_date ? String(form.expected_close_date).slice(0, 10) : ''} onChange={(e: any) => setForm({ ...form, expected_close_date: e.target.value || null })} />
        <Input label="Responsável" value={form.owner || ''} onChange={(e: any) => setForm({ ...form, owner: e.target.value })} />
        <Input label="Origem" value={form.origin || ''} onChange={(e: any) => setForm({ ...form, origin: e.target.value })} />
        <Input label="Concorrentes" value={form.competitors || ''} onChange={(e: any) => setForm({ ...form, competitors: e.target.value })} />
        <Input label="Próxima ação" value={form.next_action || ''} onChange={(e: any) => setForm({ ...form, next_action: e.target.value })} />
        <Input label="Observações" value={form.notes || ''} onChange={(e: any) => setForm({ ...form, notes: e.target.value })} />
        {editing?.status === 'lost' && <Input label="Motivo de perda" value={form.loss_reason || ''} onChange={(e: any) => setForm({ ...form, loss_reason: e.target.value })} />}
        <div className="flex justify-end gap-2 mt-4">
          <Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button>
          <Button onClick={save}>Salvar</Button>
        </div>
      </Modal>
    </div>
  )
}
