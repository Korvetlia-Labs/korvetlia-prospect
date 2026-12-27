import { useEffect, useState } from 'react'
import { api } from '../lib/tauri'
import { PageHeader, Card, Button, Input, Select, Modal, Empty } from '../components/ui'
import { open, save } from '@tauri-apps/plugin-dialog'

const entityFields: Record<string, string[]> = {
  contacts: ['full_name', 'preferred_name', 'cpf', 'job_title', 'origin', 'segment', 'status', 'notes', 'email', 'phone'],
  companies: ['legal_name', 'trade_name', 'cnpj', 'segment', 'city', 'state', 'status', 'notes'],
  leads: ['title', 'origin', 'owner', 'status', 'estimated_value'],
}

export default function Settings() {
  const [backups, setBackups] = useState<string[]>([])
  const [dir, setDir] = useState('')
  const [integrity, setIntegrity] = useState('')
  const [importEntity, setImportEntity] = useState('contacts')
  const [preview, setPreview] = useState<any>(null)
  const [importPath, setImportPath] = useState('')
  const [updateExisting, setUpdateExisting] = useState(false)
  const [importResult, setImportResult] = useState<any>(null)
  const [keep, setKeep] = useState(10)

  const loadBackups = async (d = dir) => { if (d) setBackups(await api.backupList(d)) }
  useEffect(() => { api.backupDefaultDir().then(d => { setDir(d); loadBackups(d) }) }, [])
  useEffect(() => { loadBackups() }, [dir])

  const createBackup = async () => {
    if (!dir) { alert('Informe um diretório'); return }
    const p = await api.backupCreate(dir)
    alert('Backup criado: ' + p)
    loadBackups()
  }
  const restore = async (p: string) => {
    if (!confirm('Restaurar este backup? Os dados atuais serão substituídos.')) return
    try { const r = await api.backupRestoreCurrent(p); alert('Backup restaurado com sucesso: ' + r) }
    catch (e: any) { alert('Falha ao restaurar: ' + String(e)) }
  }
  const checkIntegrity = async () => { setIntegrity(await api.dbIntegrityCheck()) }
  const prune = async () => { const n = await api.backupPrune(dir, keep); alert(`${n} backup(s) antigo(s) removido(s).`); loadBackups() }

  const chooseImport = async () => {
    const path = await open({ filters: [{ name: 'Planilhas', extensions: ['csv', 'tsv', 'xlsx', 'xls', 'ods'] }] })
    if (!path) return
    try {
      const pv = await api.importPreview(path as string, 10)
      setPreview(pv); setImportPath(path as string); setImportResult(null)
    } catch (e: any) { alert('Erro ao ler arquivo: ' + String(e)) }
  }

  const autoMapping = (): Record<string, string> => {
    const map: Record<string, string> = {}
    if (!preview) return map
    entityFields[importEntity]?.forEach(f => {
      const found = preview.headers.find((h: string) => h.toLowerCase().trim() === f || h.toLowerCase().trim() === f.replace('_name', ''))
      if (found) map[f] = found
    })
    return map
  }

  const confirmImport = async () => {
    if (!preview) return
    const mapping = autoMapping()
    if (Object.keys(mapping).length === 0) { alert('Nenhuma coluna reconhecida automaticamente. Verifique os cabeçalhos.'); return }
    if (!confirm(`Importar ${preview.total_rows} linha(s) para ${importEntity}?`)) return
    try {
      const r = await api.importData({ entity: importEntity, path: importPath, mapping, update_existing: updateExisting })
      setImportResult(r); setPreview(null)
    } catch (e: any) { alert('Erro na importação: ' + String(e)) }
  }

  return (
    <div>
      <PageHeader title="Configurações" />
      <Card className="mb-4">
        <h2 className="font-semibold mb-3">Banco de dados</h2>
        <div className="flex flex-wrap gap-2 items-center">
          <Button variant="secondary" onClick={checkIntegrity}>Verificar integridade</Button>
          {integrity && <span className="text-sm text-brand-cyan">{integrity}</span>}
        </div>
      </Card>
      <Card className="mb-4">
        <h2 className="font-semibold mb-3">Backup e restauração</h2>
        <div className="flex flex-wrap items-end gap-2">
          <div className="flex-1 min-w-[240px]"><Input label="Diretório de backups" value={dir} onChange={(e: any) => setDir(e.target.value)} /></div>
          <div className="mb-3"><Button onClick={createBackup}>Criar backup</Button></div>
          <div className="mb-3"><Button variant="ghost" onClick={() => loadBackups()}>Atualizar lista</Button></div>
        </div>
        <div className="flex flex-wrap items-end gap-2 mb-3">
          <div className="w-40"><Input label="Retenção (manter últimos)" type="number" value={keep} onChange={(e: any) => setKeep(Number(e.target.value))} /></div>
          <div className="mb-3"><Button variant="secondary" onClick={prune}>Aplicar retenção</Button></div>
        </div>
        {backups.length === 0 ? <Empty text="Nenhum backup encontrado neste diretório." /> : (
          <ul className="text-sm space-y-1">
            {backups.map(b => (
              <li key={b} className="flex items-center justify-between gap-2">
                <span className="truncate">{b}</span>
                <Button variant="ghost" onClick={() => restore(b)}>Restaurar</Button>
              </li>
            ))}
          </ul>
        )}
      </Card>
      <Card className="mb-4">
        <h2 className="font-semibold mb-3">Importação de dados (CSV, XLSX, ODS)</h2>
        <div className="grid md:grid-cols-2 gap-3">
          <Select label="Entidade de destino" value={importEntity} onChange={(e: any) => { setImportEntity(e.target.value); setPreview(null); setImportResult(null) }}>
            <option value="contacts">Contatos</option>
            <option value="companies">Empresas</option>
            <option value="leads">Leads</option>
          </Select>
          <div className="mb-3 flex items-end"><Button onClick={chooseImport}>Escolher arquivo e pré-visualizar</Button></div>
        </div>
        {importResult && (
          <div className="mt-3 p-3 rounded-lg bg-green-500/10 border border-green-500/30 text-sm">
            Importação concluída: {importResult.imported} importados, {importResult.skipped} ignorados, {importResult.rejected} rejeitados.
            {importResult.errors?.length > 0 && <ul className="mt-2 list-disc pl-4 text-red-400">{importResult.errors.map((e: string, i: number) => <li key={i}>{e}</li>)}</ul>}
          </div>
        )}
      </Card>
      <Modal open={!!preview} onClose={() => setPreview(null)} title={`Pré-visualização da importação — ${importEntity}`}>
        {preview && (
          <div>
            <p className="text-sm mb-2">Arquivo: <span className="text-brand-cyan">{importPath.split(/[\\/]/).pop()}</span> · {preview.total_rows} linha(s) de dados detectada(s).</p>
            <p className="text-sm mb-2">Colunas reconhecidas automaticamente: {Object.keys(autoMapping()).join(', ') || 'nenhuma'}</p>
            <div className="overflow-x-auto border border-slate-200 dark:border-white/10 rounded-lg mb-3">
              <table className="text-xs min-w-full">
                <thead><tr className="bg-slate-100 dark:bg-white/5">{preview.headers.map((h: string, i: number) => <th key={i} className="px-2 py-1 text-left">{h}</th>)}</tr></thead>
                <tbody>{preview.rows.map((r: string[], ri: number) => <tr key={ri} className="border-t border-slate-200 dark:border-white/10">{preview.headers.map((_: string, ci: number) => <td key={ci} className="px-2 py-1 whitespace-nowrap">{r[ci]}</td>)}</tr>)}</tbody>
              </table>
            </div>
            <label className="flex items-center gap-2 text-sm mb-3"><input type="checkbox" checked={updateExisting} onChange={(e: any) => setUpdateExisting(e.target.checked)} /> Atualizar registros existentes (correspondência por CPF/CNPJ)</label>
            <p className="text-xs text-slate-500 dark:text-gray-400 mb-3">A importação roda em transação única: em caso de falha, nada é gravado.</p>
            <div className="flex justify-end gap-2"><Button variant="ghost" onClick={() => setPreview(null)}>Cancelar</Button><Button onClick={confirmImport}>Confirmar importação</Button></div>
          </div>
        )}
      </Modal>
    </div>
  )
}
