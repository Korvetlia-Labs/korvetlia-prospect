import { ReactNode } from 'react'

export function Card({ children, className = '' }: { children: ReactNode; className?: string }) {
  return <div className={`bg-white/5 border border-white/10 rounded-xl p-4 ${className}`}>{children}</div>
}

export function Button({ children, onClick, variant = 'primary', disabled, type = 'button', className = '' }: any) {
  const base = 'px-3 py-1.5 rounded-lg text-sm font-medium transition disabled:opacity-50'
  const v = variant === 'primary' ? 'bg-brand-electric text-white hover:bg-blue-600' :
            variant === 'danger' ? 'bg-red-600 text-white hover:bg-red-700' :
            variant === 'ghost' ? 'text-gray-300 hover:bg-white/5' : 'bg-white/10 text-white hover:bg-white/15'
  return <button type={type} onClick={onClick} disabled={disabled} className={`${base} ${v} ${className}`}>{children}</button>
}

export function Input({ label, ...props }: any) {
  return (
    <label className="block mb-3">
      {label && <span className="text-xs text-gray-400 block mb-1">{label}</span>}
      <input {...props} className={`w-full bg-white/5 border border-white/10 rounded-lg px-3 py-2 text-sm outline-none focus:border-brand-electric ${props.className || ''}`} />
    </label>
  )
}

export function Select({ label, children, ...props }: any) {
  return (
    <label className="block mb-3">
      {label && <span className="text-xs text-gray-400 block mb-1">{label}</span>}
      <select {...props} className={`w-full bg-white/5 border border-white/10 rounded-lg px-3 py-2 text-sm outline-none focus:border-brand-electric ${props.className || ''}`}>{children}</select>
    </label>
  )
}

export function Textarea({ label, ...props }: any) {
  return (
    <label className="block mb-3">
      {label && <span className="text-xs text-gray-400 block mb-1">{label}</span>}
      <textarea {...props} className={`w-full bg-white/5 border border-white/10 rounded-lg px-3 py-2 text-sm outline-none focus:border-brand-electric ${props.className || ''}`} />
    </label>
  )
}

export function Modal({ open, onClose, title, children }: { open: boolean; onClose: () => void; title: string; children: ReactNode }) {
  if (!open) return null
  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 p-4">
      <div className="bg-brand-navy border border-white/10 rounded-2xl w-full max-w-2xl max-h-[90vh] overflow-y-auto">
        <div className="flex items-center justify-between p-4 border-b border-white/10">
          <h2 className="font-semibold">{title}</h2>
          <button onClick={onClose} className="text-gray-400 hover:text-white"><XIcon /></button>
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
  return <div className="text-center text-gray-400 py-12">{text}</div>
}

export function PageHeader({ title, action }: { title: string; action?: ReactNode }) {
  return (
    <div className="flex items-center justify-between mb-6">
      <h1 className="text-2xl font-bold">{title}</h1>
      {action}
    </div>
  )
}
