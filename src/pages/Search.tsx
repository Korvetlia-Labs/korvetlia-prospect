import { useEffect, useState } from 'react'
import { useSearchParams } from 'react-router-dom'
import { api } from '../lib/tauri'
import { PageHeader, Card, Empty } from '../components/ui'

export default function SearchPage() {
  const [params] = useSearchParams()
  const q = params.get('q') || ''
  const [results, setResults] = useState<any[]>([])
  useEffect(() => { if (q) api.globalSearch(q).then(setResults) }, [q])
  return (
    <div>
      <PageHeader title={`Pesquisa: ${q}`} />
      {results.length === 0 ? <Empty text="Nenhum resultado." /> : (
        <Card>
          <ul className="space-y-2">
            {results.map((r, i) => (
              <li key={i} className="border-b border-white/5 pb-2">
                <div className="text-xs text-brand-cyan">{r.entity_type} · {r.entity_id}</div>
                <div className="font-medium">{r.title}</div>
                <div className="text-sm text-gray-400" dangerouslySetInnerHTML={{ __html: r.snippet }} />
              </li>
            ))}
          </ul>
        </Card>
      )}
    </div>
  )
}
