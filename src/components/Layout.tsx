import { NavLink, Outlet, useNavigate } from 'react-router-dom'
import { LayoutDashboard, Users, Building2, Target, Briefcase, Calendar, CheckSquare, Package, FileText, BarChart3, Settings, Search, Menu, X } from 'lucide-react'
import { useState } from 'react'

const nav = [
  { to: '/', label: 'Painel', icon: LayoutDashboard },
  { to: '/contacts', label: 'Contatos', icon: Users },
  { to: '/companies', label: 'Empresas', icon: Building2 },
  { to: '/leads', label: 'Leads', icon: Target },
  { to: '/opportunities', label: 'Oportunidades', icon: Briefcase },
  { to: '/activities', label: 'Atividades', icon: Calendar },
  { to: '/tasks', label: 'Tarefas', icon: CheckSquare },
  { to: '/products', label: 'Produtos', icon: Package },
  { to: '/proposals', label: 'Propostas', icon: FileText },
  { to: '/reports', label: 'Relatórios', icon: BarChart3 },
  { to: '/settings', label: 'Configurações', icon: Settings },
]

export default function Layout() {
  const [open, setOpen] = useState(false)
  const navigate = useNavigate()
  const [q, setQ] = useState('')
  return (
    <div className="flex h-screen overflow-hidden">
      {/* sidebar */}
      <aside className={`${open ? 'translate-x-0' : '-translate-x-full'} md:translate-x-0 fixed md:static z-30 w-64 h-full bg-brand-navy border-r border-white/10 flex flex-col transition-transform`}>
        <div className="p-4 flex items-center gap-3 border-b border-white/10">
          <img src="/monogram.png" alt="KP" className="w-10 h-10" onError={(e)=>{(e.target as any).style.display='none'}} />
          <div>
            <div className="font-bold text-sm tracking-wide">KORVETLIA</div>
            <div className="text-xs text-brand-cyan">PROSPECT</div>
          </div>
        </div>
        <nav className="flex-1 overflow-y-auto p-2">
          {nav.map(({ to, label, icon: Icon }) => (
            <NavLink key={to} to={to} end={to === '/'} onClick={() => setOpen(false)}
              className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg mb-1 text-sm ${isActive ? 'bg-brand-electric text-white' : 'text-gray-300 hover:bg-white/5'}`}>
              <Icon size={18} /> {label}
            </NavLink>
          ))}
        </nav>
      </aside>
      {/* main */}
      <div className="flex-1 flex flex-col overflow-hidden">
        <header className="h-14 border-b border-white/10 flex items-center px-4 gap-3 bg-brand-navy/60 backdrop-blur">
          <button className="md:hidden" onClick={() => setOpen(!open)}><Menu /></button>
          <div className="flex-1 flex items-center gap-2 bg-white/5 rounded-lg px-3 py-1.5">
            <Search size={16} className="text-gray-400" />
            <input value={q} onChange={e => setQ(e.target.value)} onKeyDown={e => { if (e.key === 'Enter' && q.trim()) navigate(`/search?q=${encodeURIComponent(q)}`) }}
              placeholder="Pesquisa global..." className="bg-transparent outline-none flex-1 text-sm" />
          </div>
        </header>
        <main className="flex-1 overflow-y-auto p-6">
          <Outlet />
        </main>
      </div>
      {open && <div className="fixed inset-0 bg-black/50 z-20 md:hidden" onClick={() => setOpen(false)} />}
    </div>
  )
}
