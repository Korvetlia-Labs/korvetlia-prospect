import { NavLink, Outlet, useNavigate } from 'react-router-dom'
import { LayoutDashboard, Users, Building2, Target, Briefcase, Calendar, CheckSquare, Package, FileText, BarChart3, Settings, Search, Menu, X, Moon, Sun, GitBranch, Wallet, Tags, SlidersHorizontal, CalendarDays } from 'lucide-react'
import { useEffect, useState } from 'react'

const nav = [
  { to: '/', label: 'Painel', icon: LayoutDashboard },
  { to: '/contacts', label: 'Contatos', icon: Users },
  { to: '/companies', label: 'Empresas', icon: Building2 },
  { to: '/leads', label: 'Leads', icon: Target },
  { to: '/opportunities', label: 'Oportunidades', icon: Briefcase },
  { to: '/pipelines', label: 'Funis', icon: GitBranch },
  { to: '/clients', label: 'Carteira', icon: Wallet },
  { to: '/activities', label: 'Atividades', icon: Calendar },
  { to: '/tasks', label: 'Tarefas', icon: CheckSquare },
  { to: '/agenda', label: 'Agenda', icon: CalendarDays },
  { to: '/products', label: 'Produtos', icon: Package },
  { to: '/proposals', label: 'Propostas', icon: FileText },
  { to: '/reports', label: 'Relatórios', icon: BarChart3 },
  { to: '/tags', label: 'Etiquetas', icon: Tags },
  { to: '/custom-fields', label: 'Campos', icon: SlidersHorizontal },
  { to: '/settings', label: 'Configurações', icon: Settings },
]

const mobileNav = [
  { to: '/', label: 'Painel', icon: LayoutDashboard },
  { to: '/contacts', label: 'Contatos', icon: Users },
  { to: '/opportunities', label: 'Negócios', icon: Briefcase },
  { to: '/tasks', label: 'Tarefas', icon: CheckSquare },
  { to: '/settings', label: 'Mais', icon: Settings },
]

export default function Layout() {
  const [open, setOpen] = useState(false)
  const [collapsed, setCollapsed] = useState(false)
  const [theme, setTheme] = useState<'dark' | 'light'>(() => (localStorage.getItem('kp-theme') as 'dark' | 'light') || 'dark')
  const navigate = useNavigate()
  const [q, setQ] = useState('')

  useEffect(() => {
    document.documentElement.classList.toggle('dark', theme === 'dark')
    document.body.style.background = theme === 'dark' ? '#07132E' : '#F3F6FB'
    document.body.style.color = theme === 'dark' ? '#E6ECF5' : '#0B1B33'
    localStorage.setItem('kp-theme', theme)
  }, [theme])

  const mode = theme === 'dark'
  return (
    <div className={`flex h-screen overflow-hidden ${mode ? 'bg-brand-navy text-gray-100' : 'bg-slate-100 text-slate-900'}`}>
      {/* sidebar */}
      <aside className={`${open ? 'translate-x-0' : '-translate-x-full'} md:translate-x-0 fixed md:static z-30 ${collapsed ? 'md:w-16' : 'md:w-64'} w-64 h-full ${mode ? 'bg-brand-navy border-white/10' : 'bg-white border-slate-200'} border-r flex flex-col transition-all`}>
        <div className="p-3 flex items-center gap-2 border-b border-white/10 min-h-[56px]">
          <img src="/monogram.png" alt="Korvetlia Prospect" className="w-10 h-10 shrink-0 object-contain" />
          {!collapsed && (
            <div className="min-w-0">
              <div className="font-bold text-sm tracking-wide truncate">KORVETLIA</div>
              <div className="text-xs text-brand-cyan">PROSPECT</div>
            </div>
          )}
          <button className="ml-auto md:hidden" aria-label="Fechar menu" onClick={() => setOpen(false)}><X size={18} /></button>
        </div>
        <nav className="flex-1 overflow-y-auto p-2" aria-label="Navegação principal">
          {nav.map(({ to, label, icon: Icon }) => (
            <NavLink key={to} to={to} end={to === '/'} onClick={() => setOpen(false)} title={label}
              className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg mb-0.5 text-sm transition ${isActive ? 'bg-brand-electric text-white' : (mode ? 'text-gray-300 hover:bg-white/5' : 'text-slate-600 hover:bg-slate-100')}`}>
              <Icon size={18} className="shrink-0" /> {!collapsed && <span className="truncate">{label}</span>}
            </NavLink>
          ))}
        </nav>
        <button onClick={() => setCollapsed(!collapsed)} className="hidden md:block text-xs py-2 border-t border-white/10 opacity-70 hover:opacity-100" aria-label="Recolher barra lateral">
          {collapsed ? '»' : '« Recolher'}
        </button>
      </aside>

      {/* main */}
      <div className="flex-1 flex flex-col overflow-hidden min-w-0">
        <header className={`h-14 border-b flex items-center px-3 md:px-4 gap-2 md:gap-3 ${mode ? 'bg-brand-navy/70 border-white/10' : 'bg-white border-slate-200'}`}>
          <button className="md:hidden p-2" aria-label="Abrir menu" onClick={() => setOpen(!open)}><Menu /></button>
          <img src="/monogram.png" alt="" className="w-7 h-7 md:hidden object-contain" />
          <form className={`flex-1 flex items-center gap-2 rounded-lg px-3 py-1.5 ${mode ? 'bg-white/5' : 'bg-slate-100'}`} onSubmit={e => { e.preventDefault(); if (q.trim()) navigate(`/search?q=${encodeURIComponent(q)}`) }}>
            <Search size={16} className="text-gray-400 shrink-0" />
            <input value={q} onChange={e => setQ(e.target.value)} placeholder="Pesquisar contatos, empresas, oportunidades..." aria-label="Pesquisa global"
              className="bg-transparent outline-none flex-1 text-sm min-w-0" />
          </form>
          <button onClick={() => setTheme(mode ? 'light' : 'dark')} className="p-2 rounded-lg hover:bg-white/10" aria-label={mode ? 'Ativar tema claro' : 'Ativar tema escuro'} title={mode ? 'Tema claro' : 'Tema escuro'}>
            {mode ? <Sun size={18} /> : <Moon size={18} />}
          </button>
        </header>
        <main className="flex-1 overflow-y-auto p-3 md:p-6 pb-24 md:pb-6">
          <Outlet />
        </main>
      </div>

      {/* mobile bottom nav */}
      <nav className={`md:hidden fixed bottom-0 left-0 right-0 z-30 grid grid-cols-5 border-t ${mode ? 'bg-brand-navy border-white/10' : 'bg-white border-slate-200'}`} aria-label="Navegação móvel" style={{ paddingBottom: 'env(safe-area-inset-bottom)' }}>
        {mobileNav.map(({ to, label, icon: Icon }) => (
          <NavLink key={to} to={to} end={to === '/'} className={({ isActive }) => `flex flex-col items-center justify-center py-2 text-[11px] gap-0.5 ${isActive ? 'text-brand-cyan' : (mode ? 'text-gray-400' : 'text-slate-500')}`}>
            <Icon size={20} /> {label}
          </NavLink>
        ))}
      </nav>
      {open && <div className="fixed inset-0 bg-black/50 z-20 md:hidden" onClick={() => setOpen(false)} />}
    </div>
  )
}
