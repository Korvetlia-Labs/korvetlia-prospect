import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Modal, Empty } from '../components/ui'
import { Plus, Trash2, Pencil } from 'lucide-react'

export default function Pipelines() {
  const [pipelines, setPipelines] = useState<any[]>([])
  const [open, setOpen] = useState(false)
  const [form, setForm] = useState<any>({ name: '', description: '' })
  const [stageForm, setStageForm] = useState<any>({ pipeline_id: '', name: '', sort_order: 0, probability: 0 })
  const [stageOpen, setStageOpen] = useState(false)
  const [editStage, setEditStage] = useState<any>(null)
  const [stageEdit, setStageEdit] = useState<any>({ id: '', name: '', sort_order: 0, probability: 0 })

  const load = async () => {
    await api.pipelineEnsureDefault()
    setPipelines(await api.pipelinesList())
  }
  useEffect(() => { load() }, [])

  const savePipeline = async () => {
    await api.pipelinesCreate(form)
    setOpen(false); setForm({ name: '', description: '' }); load()
  }
  const delPipeline = async (id: string) => {
    if (confirm('Excluir funil? As oportunidades vinculadas também serão removidas.')) { await api.pipelinesDelete(id); load() }
  }
  const saveStage = async () => {
    await api.stagesCreate({ ...stageForm, sort_order: Number(stageForm.sort_order), probability: Number(stageForm.probability) })
    setStageOpen(false); setStageForm({ pipeline_id: '', name: '', sort_order: 0, probability: 0 }); load()
  }
  const updateStage = async () => {
    await api.stagesUpdate(stageEdit.id, stageEdit.name, Number(stageEdit.sort_order), Number(stageEdit.probability))
    setEditStage(null); load()
  }
  const delStage = async (id: string) => {
    if (confirm('Excluir etapa?')) { await api.stagesDelete(id); load() }
  }

  return (
    <div>
      <PageHeader title="Funis comerciais" action={<Button onClick={() => setOpen(true)}><Plus size={16} className="inline mr-1" />Novo funil</Button>} />
      {pipelines.length === 0 ? <Empty text="Nenhum funil cadastrado." /> : (
        <div className="space-y-4">
          {pipelines.map(p => (
            <Card key={p.id}>
              <div className="flex items-center justify-between mb-3">
                <div>
                  <h2 className="font-semibold">{p.name} {!p.is_active && <span className="text-xs opacity-60">(arquivado)</span>}</h2>
                  <p className="text-xs text-slate-500 dark:text-gray-400">{p.description || 'Sem descrição'}</p>
                </div>
                <div className="flex gap-2">
                  <Button variant="secondary" onClick={() => { setStageForm({ pipeline_id: p.id, name: '', sort_order: (p.stages?.length || 0) * 10, probability: 0 }); setStageOpen(true) }}>+ Etapa</Button>
                  <Button variant="ghost" onClick={() => delPipeline(p.id)} aria-label="Excluir funil"><Trash2 size={14} /></Button>
                </div>
              </div>
              <div className="flex flex-wrap gap-2">
                {(p.stages || []).map((s: any) => (
                  <div key={s.id} className="flex items-center gap-2 px-3 py-1.5 rounded-lg bg-slate-100 dark:bg-white/5 text-xs">
                    <span className="font-medium">{s.name}</span>
                    <span className="text-brand-cyan">{s.probability}%</span>
                    <button onClick={() => { setEditStage(s); setStageEdit({ id: s.id, name: s.name, sort_order: s.sort_order, probability: s.probability }) }} className="opacity-60 hover:opacity-100" aria-label="Editar etapa"><Pencil size={12} /></button>
                    <button onClick={() => delStage(s.id)} className="opacity-60 hover:opacity-100 hover:text-red-400" aria-label="Excluir etapa"><Trash2 size={12} /></button>
                  </div>
                ))}
              </div>
            </Card>
          ))}
        </div>
      )}
      <Modal open={open} onClose={() => setOpen(false)} title="Novo funil">
        <Input label="Nome" value={form.name} onChange={(e: any) => setForm({ ...form, name: e.target.value })} />
        <Input label="Descrição" value={form.description} onChange={(e: any) => setForm({ ...form, description: e.target.value })} />
        <div className="flex justify-end gap-2"><Button variant="ghost" onClick={() => setOpen(false)}>Cancelar</Button><Button onClick={savePipeline}>Salvar</Button></div>
      </Modal>
      <Modal open={stageOpen} onClose={() => setStageOpen(false)} title="Nova etapa">
        <Input label="Nome" value={stageForm.name} onChange={(e: any) => setStageForm({ ...stageForm, name: e.target.value })} />
        <Input label="Ordem" type="number" value={stageForm.sort_order} onChange={(e: any) => setStageForm({ ...stageForm, sort_order: e.target.value })} />
        <Input label="Probabilidade padrão (%)" type="number" value={stageForm.probability} onChange={(e: any) => setStageForm({ ...stageForm, probability: e.target.value })} />
        <div className="flex justify-end gap-2"><Button variant="ghost" onClick={() => setStageOpen(false)}>Cancelar</Button><Button onClick={saveStage}>Salvar</Button></div>
      </Modal>
      <Modal open={!!editStage} onClose={() => setEditStage(null)} title="Editar etapa">
        <Input label="Nome" value={stageEdit.name} onChange={(e: any) => setStageEdit({ ...stageEdit, name: e.target.value })} />
        <Input label="Ordem" type="number" value={stageEdit.sort_order} onChange={(e: any) => setStageEdit({ ...stageEdit, sort_order: e.target.value })} />
        <Input label="Probabilidade padrão (%)" type="number" value={stageEdit.probability} onChange={(e: any) => setStageEdit({ ...stageEdit, probability: e.target.value })} />
        <div className="flex justify-end gap-2"><Button variant="ghost" onClick={() => setEditStage(null)}>Cancelar</Button><Button onClick={updateStage}>Salvar</Button></div>
      </Modal>
    </div>
  )
}
