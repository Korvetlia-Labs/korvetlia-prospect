import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Empty } from '../components/ui'
import { Plus, Trash2 } from 'lucide-react'

export default function Tags() {
  const [items, setItems] = useState<any[]>([])
  const [name, setName] = useState('')
  const load = () => api.tagsList().then(setItems)
  useEffect(() => { load() }, [])
  const create = async () => {
    if (!name.trim()) return
    await api.tagsCreate({ name: name.trim() })
    setName(''); load()
  }
  const del = async (id: string) => { if (confirm('Excluir etiqueta?')) { await api.tagsDelete(id); load() } }
  return (
    <div>
      <PageHeader title="Etiquetas" />
      <Card className="mb-4">
        <div className="flex flex-wrap items-end gap-2">
          <div className="flex-1 min-w-[200px]"><Input label="Nova etiqueta" value={name} onChange={(e: any) => setName(e.target.value)} placeholder="Ex.: cliente-vip" /></div>
          <Button onClick={create}><Plus size={16} className="inline mr-1" />Adicionar</Button>
        </div>
      </Card>
      {items.length === 0 ? <Empty text="Nenhuma etiqueta cadastrada." /> : (
        <Card>
          <div className="flex flex-wrap gap-2">
            {items.map(t => (
              <span key={t.id} className="inline-flex items-center gap-2 px-3 py-1 rounded-full bg-brand-electric/20 border border-brand-electric/40 text-sm">
                {t.name}
                <button onClick={() => del(t.id)} aria-label={`Excluir ${t.name}`} className="hover:text-red-400"><Trash2 size={12} /></button>
              </span>
            ))}
          </div>
        </Card>
      )}
    </div>
  )
}
