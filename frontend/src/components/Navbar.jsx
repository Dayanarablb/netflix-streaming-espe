import { Link, NavLink } from 'react-router-dom'
import { useAuth0 } from '@auth0/auth0-react'

export default function Navbar({ role, overlay = false }) {
  const { isAuthenticated, logout, user } = useAuth0()
  const link = ({ isActive }) => `px-3 py-2 rounded ${isActive ? 'bg-netflix text-white' : 'text-gray-300 hover:text-white'}`

  if (!isAuthenticated) {
    return (
      <header className={overlay ? 'absolute inset-x-0 top-0 z-30 bg-gradient-to-b from-black/70 to-transparent' : 'bg-black/90 border-b border-zinc-800 sticky top-0 z-30'}>
        <div className={`max-w-7xl mx-auto ${overlay ? 'px-6 py-6 md:px-10' : 'px-4 py-3'}`}>
          <Link to="/" className="text-netflix text-2xl font-black tracking-wide drop-shadow">NETFLIX ESPE</Link>
        </div>
      </header>
    )
  }

  return (
    <header className="bg-black/90 border-b border-zinc-800 sticky top-0 z-30">
      <div className="max-w-7xl mx-auto px-4 py-3 flex items-center justify-between gap-4 flex-wrap">
        <Link to="/" className="text-netflix text-2xl font-black tracking-wide">NETFLIX ESPE</Link>
        <nav className="flex gap-2 flex-wrap text-sm">
          <NavLink to="/" className={link}>Catálogo</NavLink>
          <NavLink to="/stats" className={link}>Estadísticas</NavLink>
          {role === 'admin' && <NavLink to="/admin" className={link}>Panel Admin</NavLink>}
        </nav>
        <div className="flex items-center gap-3 text-sm">
          <div className="text-right">
            <div className="text-gray-200">{user?.name || user?.email}</div>
            <div className="text-xs text-gray-400">Rol: <span className={role === 'admin' ? 'text-green-400' : 'text-blue-300'}>{role || 'reader'}</span></div>
          </div>
          <button onClick={() => logout({ logoutParams: { returnTo: window.location.origin } })} className="bg-zinc-800 hover:bg-zinc-700 px-3 py-2 rounded">Cerrar sesión</button>
        </div>
      </div>
    </header>
  )
}

