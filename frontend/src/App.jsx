import { useEffect, useState } from 'react'
import { Routes, Route, Navigate, useLocation } from 'react-router-dom'
import { useAuth0 } from '@auth0/auth0-react'
import Navbar from './components/Navbar'
import Landing from './components/Landing'
import AlertBanner from './components/AlertBanner'
import Catalog from './pages/Catalog'
import Stats from './pages/Stats'
import Admin from './pages/Admin'
import { AlertProvider, useAlert } from './context/AlertContext'
import { apiFetch } from './api/client'

function InnerApp() {
  const { isAuthenticated, getAccessTokenSilently } = useAuth0()
  const { show } = useAlert()
  const location = useLocation()
  const [role, setRole] = useState('reader')
  const isLanding = !isAuthenticated && location.pathname === '/'

  useEffect(() => { (async () => {
    if (!isAuthenticated) { setRole('reader'); return }
    try {
      const token = await getAccessTokenSilently()
      const me = await apiFetch('/api/me', {}, token)
      setRole(me.role || 'reader')
    } catch (e) { show('error', `No se pudo obtener perfil: ${e.message}`, e.code) }
  })() }, [isAuthenticated])

  return (
    <div className="relative min-h-screen bg-neutral-950">
      <Navbar role={role} overlay={isLanding} />
      <AlertBanner />
      <Routes>
        <Route path="/" element={isAuthenticated ? <Catalog /> : <Landing />} />
        <Route path="/stats" element={<Stats />} />
        <Route path="/admin" element={role === 'admin' ? <Admin /> : <Navigate to="/" />} />
      </Routes>
      {!isLanding && <footer className="border-t border-zinc-800 text-gray-500 text-xs px-4 py-6 mt-10 text-center">Netflix Streaming ESPE — React + Rust + PostgreSQL + Auth0 + Elasticsearch</footer>}
    </div>
  )
}

export default function App() {
  return <AlertProvider><InnerApp /></AlertProvider>
}

