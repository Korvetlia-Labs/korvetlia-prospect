import { BrowserRouter, Routes, Route, Navigate } from 'react-router-dom'
import Layout from './components/Layout'
import Dashboard from './pages/Dashboard'
import Contacts from './pages/Contacts'
import Companies from './pages/Companies'
import Leads from './pages/Leads'
import Opportunities from './pages/Opportunities'
import Activities from './pages/Activities'
import Tasks from './pages/Tasks'
import Products from './pages/Products'
import Proposals from './pages/Proposals'
import Reports from './pages/Reports'
import Settings from './pages/Settings'
import SearchPage from './pages/Search'
import Pipelines from './pages/Pipelines'
import Clients from './pages/Clients'
import Tags from './pages/Tags'
import CustomFields from './pages/CustomFields'
import Agenda from './pages/Agenda'

export default function App() {
  return (
    <BrowserRouter>
      <Routes>
        <Route element={<Layout />}>
          <Route path="/" element={<Dashboard />} />
          <Route path="/contacts" element={<Contacts />} />
          <Route path="/companies" element={<Companies />} />
          <Route path="/leads" element={<Leads />} />
          <Route path="/opportunities" element={<Opportunities />} />
          <Route path="/pipelines" element={<Pipelines />} />
          <Route path="/clients" element={<Clients />} />
          <Route path="/activities" element={<Activities />} />
          <Route path="/tasks" element={<Tasks />} />
          <Route path="/agenda" element={<Agenda />} />
          <Route path="/products" element={<Products />} />
          <Route path="/proposals" element={<Proposals />} />
          <Route path="/reports" element={<Reports />} />
          <Route path="/tags" element={<Tags />} />
          <Route path="/custom-fields" element={<CustomFields />} />
          <Route path="/settings" element={<Settings />} />
          <Route path="/search" element={<SearchPage />} />
          <Route path="*" element={<Navigate to="/" replace />} />
        </Route>
      </Routes>
    </BrowserRouter>
  )
}
