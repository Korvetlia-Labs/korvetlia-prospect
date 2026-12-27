import { ReactNode } from 'react'

export function Card({ children, className = '' }: { children: ReactNode; className?: string }) {
  return <div className={`bg-white dark:bg-white/5 border border-slate-200 dark:border-white/10 rounded-xl p-4 ${className}`}>{children}</div>
}

export function Button({ children, onClick, variant = 'primary', disabled, type = 'button', className = '' }: any) {
  const base = 'px-3 py-1.5 rounded-lg text-sm font-medium transition disabled:opacity-50 focus:outline-none focus:ring-2 focus:ring-brand-cyan/60'
  const v = variant === 'primary' ? 'bg-brand-electric text-white hover:bg-blue-600' :
            variant === 'danger' ? 'bg-red-600 text-white hover:bg-red-700' :
            variant === 'ghost' ? 'text-slate-600 dark:text-gray-300 hover:bg-slate-100 dark:hover:bg-white/5' : 'bg-slate-200 dark:bg-white/10 text-slate-800 dark:text-white hover:bg-slate-300 dark:hover:bg-white/15'
  return <button type={type} onClick={onClick} disabled={disabled} className={`${base} ${v} ${className}`}>{children}</button>
}

const fieldCls = 'w-full bg-slate-50 dark:bg-white/5 border border-slate-300 dark:border-white/10 rounded-lg px-3 py-2 text-sm outline-none focus:border-brand-electric text-slate-900 dark:text-white'

export function Input({ label, ...props }: any) {
  return (
    <label className="block mb-3">
      {label && <span className="text-xs text-slate-500 dark:text-gray-400 block mb-1">{label}</span>}
      <input {...props} className={`${fieldCls} ${props.className || ''}`} />
    </label>
  )
}

export function Select({ label, children, ...props }: any) {
  return (
    <label className="block mb-3">
      {label && <span className="text-xs text-slate-500 dark:text-gray-400 block mb-1">{label}</span>}
      <select {...props} className={`${fieldCls} ${props.className || ''}`}>{children}</select>
    </label>
  )
}

export function Textarea({ label, ...props }: any) {
  return (
    <label className="block mb-3">
      {label && <span className="text-xs text-slate-500 dark:text-gray-400 block mb-1">{label}</span>}
      <textarea {...props} className={`${fieldCls} ${props.className || ''}`} />
    </label>
  )
}

export function Modal({ open, onClose, title, children }: { open: boolean; onClose: () => void; title: string; children: ReactNode }) {
  if (!open) return null
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-3 md:p-4" role="dialog" aria-modal="true" aria-label={title}>
      <div className="bg-white dark:bg-brand-navy border border-slate-200 dark:border-white/10 rounded-2xl w-full max-w-2xl max-h-[92vh] overflow-y-auto text-slate-900 dark:text-white">
        <div className="flex items-center justify-between p-4 border-b border-slate-200 dark:border-white/10 sticky top-0 bg-inherit z-10">
          <h2 className="font-semibold">{title}</h2>
          <button onClick={onClose} aria-label="Fechar" className="text-slate-400 hover:text-slate-700 dark:hover:text-white"><XIcon /></button>
        </div>
        <div className="p-4">{children}</div>
      </div>
    </div>
  )
}

function XIcon() {
  return <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2"><path d="M18 6L6 18M6 6l12 12"/></svg>
}

export function Empty({ text }: { text: string }) {
  return <div className="text-center text-slate-400 dark:text-gray-400 py-12">{text}</div>
}

export function PageHeader({ title, action }: { title: string; action?: ReactNode }) {
  return (
    <div className="flex flex-wrap items-center justify-between gap-3 mb-6">
      <h1 className="text-2xl font-bold">{title}</h1>
      {action}
    </div>
  )
}
