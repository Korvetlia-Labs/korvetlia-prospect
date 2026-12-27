import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input } from '../components/ui'
import { open, save } from '@tauri-apps/plugin-dialog'

export default function Settings() {
  const [backups, setBackups] = useState<string[]>([])
  const [dir, setDir] = useState('')
  const loadBackups = async () => { if (dir) setBackups(await api.backupList(dir)) }
  useEffect(() => { loadBackups() }, [dir])
  const createBackup = async () => {
    if (!dir) { alert('Informe um diretório'); return }
    const p = await api.backupCreate(dir)
    alert('Backup criado: ' + p)
    loadBackups()
  }
  const restore = async (p: string) => {
    if (!confirm('Restaurar backup? O aplicativo precisará ser reiniciado.')) return
    await api.backupRestore(p, '')
    alert('Restauração agendada. Reinicie o aplicativo.')
  }
  const doImport = async (entity: string) => {
    const path = await open({ filters: [{ name: 'CSV', extensions: ['csv'] }] })
    if (path) {
      const r = await api.importCsv(entity, path as string)
      alert(r)
    }
  }
  return (
    <div>
      <PageHeader title="Configurações" />
      <Card className="mb-4">
        <h2 className="font-semibold mb-3">Backup</h2>
        <Input label="Diretório de backups" value={dir} onChange={(e: any) => setDir(e.target.value)} />
        <div className="flex gap-2 mb-3">
          <Button onClick={createBackup}>Criar backup</Button>
          <Button variant="ghost" onClick={loadBackups}>Listar</Button>
        </div>
        <ul className="text-sm space-y-1">
          {backups.map(b => (
            <li key={b} className="flex items-center justify-between">
              <span className="truncate">{b}</span>
              <Button variant="ghost" onClick={() => restore(b)}>Restaurar</Button>
            </li>
          ))}
        </ul>
      </Card>
      <Card>
        <h2 className="font-semibold mb-3">Importação CSV</h2>
        <div className="flex gap-2">
          <Button onClick={() => doImport('contacts')}>Importar contatos</Button>
          <Button onClick={() => doImport('companies')}>Importar empresas</Button>
        </div>
      </Card>
    </div>
  )
}
