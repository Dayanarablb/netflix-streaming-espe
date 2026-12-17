import { useEffect, useState } from 'react'
import { Routes, Route, Navigate } from 'react-router-dom'
import { useAuth0 } from '@auth0/auth0-react'
import Navbar from './components/Navbar'
import AlertBanner from './components/AlertBanner'
import Catalog from './pages/Catalog'
import Stats from './pages/Stats'
import Admin from './pages/Admin'
import { AlertProvider, useAlert } from './context/AlertContext'
import { apiFetch } from './api/client'

function InnerApp() {
  const { isAuthenticated, getAccessTokenSilently } = useAuth0()
  const { show } = useAlert()
  const [role, setRole] = useState('reader')

  useEffect(() => { (async () => {
    if (!isAuthenticated) { setRole('reader'); return }
    try {
      const token = await getAccessTokenSilently()
      const me = await apiFetch('/api/me', {}, token)
      setRole(me.role || 'reader')
    } catch (e) { show('error', `No se pudo obtener perfil: ${e.message}`, e.code) }
  })() }, [isAuthenticated])

  return (
    <div className="min-h-screen bg-dark">
      <Navbar role={role} />
      <AlertBanner />
      <Routes>
        <Route path="/" element={<Catalog />} />
        <Route path="/stats" element={<Stats />} />
        <Route path="/admin" element={role === 'admin' ? <Admin /> : <Navigate to="/" />} />
      </Routes>
      <footer className="border-t border-zinc-800 text-gray-500 text-xs px-4 py-6 mt-10 text-center">Netflix Streaming ESPE — React + Rust + PostgreSQL + Auth0 + Elasticsearch</footer>
    </div>
  )
}

export default function App() {
  return <AlertProvider><InnerApp /></AlertProvider>
}
