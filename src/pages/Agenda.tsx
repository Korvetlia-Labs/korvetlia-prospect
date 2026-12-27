import { useEffect, useMemo, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Empty } from '../components/ui'

type View = 'day' | 'week' | 'month'

function startOfDay(d: Date) { const x = new Date(d); x.setHours(0, 0, 0, 0); return x }
function addDays(d: Date, n: number) { const x = new Date(d); x.setDate(x.getDate() + n); return x }
function isoDate(d: Date) { return d.toISOString().slice(0, 10) }

export default function Agenda() {
  const [activities, setActivities] = useState<any[]>([])
  const [tasks, setTasks] = useState<any[]>([])
  const [view, setView] = useState<View>('day')
  const [anchor, setAnchor] = useState(() => startOfDay(new Date()))

  const load = () => { api.activitiesList().then(setActivities); api.tasksList().then(setTasks) }
  useEffect(() => { load() }, [])

  const range = useMemo(() => {
    const start = new Date(anchor)
    if (view === 'week') { start.setDate(start.getDate() - start.getDay()) }
    if (view === 'month') { start.setDate(1) }
    const end = new Date(start)
    if (view === 'day') end.setDate(end.getDate() + 1)
    else if (view === 'week') end.setDate(end.getDate() + 7)
    else end.setMonth(end.getMonth() + 1)
    return { start, end }
  }, [anchor, view])

  const events = useMemo(() => {
    const list: any[] = []
    const inRange = (s?: string | null) => { if (!s) return false; const d = new Date(s); return d >= range.start && d < range.end }
    activities.forEach(a => { if (inRange(a.scheduled_at)) list.push({ kind: 'activity', id: a.id, title: a.title, date: a.scheduled_at, status: a.status, type: a.type }) })
    tasks.forEach(t => { if (inRange(t.due_at)) list.push({ kind: 'task', id: t.id, title: t.title, date: t.due_at, status: t.status, type: 'task', priority: t.priority }) })
    return list.sort((a, b) => String(a.date).localeCompare(String(b.date)))
  }, [activities, tasks, range])

  const step = (dir: number) => {
    const d = new Date(anchor)
    if (view === 'day') d.setDate(d.getDate() + dir)
    else if (view === 'week') d.setDate(d.getDate() + 7 * dir)
    else d.setMonth(d.getMonth() + dir)
    setAnchor(startOfDay(d))
  }

  const toggle = async (ev: any) => {
    if (ev.kind === 'task') {
      await api.tasksUpdate(ev.id, { title: ev.title, status: ev.status === 'done' ? 'pending' : 'done', due_at: ev.date })
    } else {
      const a = activities.find(x => x.id === ev.id)
      await api.activitiesUpdate(ev.id, { ...a, status: a.status === 'done' ? 'pending' : 'done' })
    }
    load()
  }

  const periodLabel = view === 'month' ? range.start.toLocaleDateString('pt-BR', { month: 'long', year: 'numeric' }) :
    view === 'week' ? `${isoDate(range.start)} — ${isoDate(addDays(range.end, -1))}` : isoDate(range.start)

  return (
    <div>
      <PageHeader title="Agenda" action={
        <div className="flex flex-wrap gap-2">
          {(['day', 'week', 'month'] as View[]).map(v => (
            <Button key={v} variant={view === v ? 'primary' : 'secondary'} onClick={() => setView(v)}>
              {v === 'day' ? 'Diária' : v === 'week' ? 'Semanal' : 'Mensal'}
            </Button>
          ))}
        </div>
      } />
      <Card className="mb-4">
        <div className="flex items-center justify-between gap-2">
          <Button variant="secondary" onClick={() => step(-1)} aria-label="Período anterior">← Anterior</Button>
          <div className="font-semibold text-center flex-1">{periodLabel}</div>
          <Button variant="secondary" onClick={() => setAnchor(startOfDay(new Date()))}>Hoje</Button>
          <Button variant="secondary" onClick={() => step(1)} aria-label="Próximo período">Próximo →</Button>
        </div>
      </Card>
      {events.length === 0 ? <Empty text="Nenhum compromisso ou tarefa neste período." /> : (
        <div className="space-y-2">
          {events.map(ev => (
            <Card key={ev.kind + ev.id} className="flex items-center gap-3">
              <button onClick={() => toggle(ev)} aria-label={ev.status === 'done' ? 'Reabrir' : 'Concluir'}
                className={`w-5 h-5 rounded-full border-2 shrink-0 ${ev.status === 'done' ? 'bg-green-500 border-green-500' : 'border-slate-400'}`} />
              <div className="min-w-0 flex-1">
                <div className={`text-sm font-medium truncate ${ev.status === 'done' ? 'line-through opacity-60' : ''}`}>{ev.title}</div>
                <div className="text-xs text-slate-500 dark:text-gray-400">
                  {ev.kind === 'task' ? 'Tarefa' : `Atividade (${ev.type})`} · {String(ev.date).replace('T', ' ').slice(0, 16)}
                  {ev.priority ? ` · Prioridade: ${ev.priority}` : ''}
                </div>
              </div>
              <span className={`text-xs px-2 py-0.5 rounded-full ${ev.status === 'done' ? 'bg-green-500/20 text-green-500' : 'bg-amber-500/20 text-amber-500'}`}>{ev.status}</span>
            </Card>
          ))}
        </div>
      )}
    </div>
  )
}
