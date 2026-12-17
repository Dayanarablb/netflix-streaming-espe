import { useEffect, useState } from 'react'
import { useAuth0 } from '@auth0/auth0-react'
import { apiFetch } from '../api/client'
import { useAlert } from '../context/AlertContext'
import MovieCard from '../components/MovieCard'

export default function Catalog() {
  const { getAccessTokenSilently, isAuthenticated, loginWithRedirect } = useAuth0()
  const { show } = useAlert()
  const [q, setQ] = useState('')
  const [movies, setMovies] = useState([])
  const [shows, setShows] = useState([])
  const [selected, setSelected] = useState(null)

  const load = async () => {
    if (!isAuthenticated) return
    try {
      const token = await getAccessTokenSilently()
      const m = await apiFetch(`/api/movies?title=${encodeURIComponent(q)}&page=1&per_page=12`, {}, token)
      const s = await apiFetch(`/api/tv-shows?title=${encodeURIComponent(q)}`, {}, token)
      setMovies(m.items || [])
      setShows(s || [])
    } catch (e) { show('error', e.message, e.code) }
  }

  useEffect(() => { load() }, [isAuthenticated])

  const openMovie = async (id) => {
    try { const token = await getAccessTokenSilently(); const data = await apiFetch(`/api/movies/${id}`, {}, token); setSelected({ type: 'movie', data }) } catch(e){ show('error', e.message, e.code) }
  }
  const openShow = async (id) => {
    try { const token = await getAccessTokenSilently(); const data = await apiFetch(`/api/tv-shows/${id}`, {}, token); setSelected({ type: 'show', data }) } catch(e){ show('error', e.message, e.code) }
  }

  if (!isAuthenticated) {
    return <div className="max-w-4xl mx-auto px-4 py-20 text-center">
      <h1 className="text-5xl font-black mb-4">Películas y series.</h1>
      <p className="text-gray-300 mb-8">Inicia sesión con Google/Auth0 para consumir la API protegida con JWT.</p>
      <button onClick={() => loginWithRedirect()} className="bg-netflix px-6 py-3 rounded font-semibold">Iniciar sesión</button>
    </div>
  }

  return (
    <div className="max-w-7xl mx-auto px-4 py-8">
      <div className="flex gap-3 mb-6 flex-wrap">
        <input value={q} onChange={e => setQ(e.target.value)} placeholder="Buscar por título..." className="bg-zinc-900 border border-zinc-700 rounded px-4 py-2 flex-1 min-w-60" />
        <button onClick={load} className="bg-netflix px-5 py-2 rounded font-semibold">Buscar</button>
      </div>

      <h2 className="text-2xl font-bold mb-4">Películas</h2>
      <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4 mb-10">
        {movies.map(m => <MovieCard key={m.id} item={m} type="Movie" onOpen={() => openMovie(m.id)} />)}
      </div>

      <h2 className="text-2xl font-bold mb-4">Series</h2>
      <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
        {shows.map(s => <MovieCard key={s.id} item={s} type="TV Show" onOpen={() => openShow(s.id)} />)}
      </div>

      {selected && (
        <div className="fixed inset-0 bg-black/70 flex items-center justify-center p-4 z-30" onClick={() => setSelected(null)}>
          <div className="bg-panel max-w-2xl w-full rounded-lg border border-zinc-700 p-6" onClick={e => e.stopPropagation()}>
            {selected.type === 'movie' ? (
              <>
                <h3 className="text-3xl font-bold mb-2">{selected.data.title}</h3>
                <p className="text-gray-300 mb-2">Original: {selected.data.original_title || 'N/A'} | Idioma: {selected.data.locale || 'N/A'}</p>
                <p className="text-gray-300 mb-2">Estreno: {selected.data.release_date || 'N/A'} | Runtime: {selected.data.runtime || 'N/A'} min</p>
                <p className="text-gray-400">Global: {String(selected.data.available_globally)}</p>
              </>
            ) : (
              <>
                <h3 className="text-3xl font-bold mb-2">{selected.data.tv_show.title}</h3>
                <p className="text-gray-300 mb-4">Estreno: {selected.data.tv_show.release_date || 'N/A'} | Idioma: {selected.data.tv_show.locale || 'N/A'}</p>
                <h4 className="font-semibold mb-2">Temporadas</h4>
                <ul className="space-y-2 max-h-60 overflow-auto">
                  {selected.data.seasons?.length ? selected.data.seasons.map(se => (
                    <li key={se.id} className="bg-zinc-900 border border-zinc-800 rounded px-3 py-2 text-sm">
                      #{se.season_number ?? '-'} — {se.title} ({se.runtime ?? 'N/A'} min)
                    </li>
                  )) : <li className="text-gray-400 text-sm">Sin temporadas registradas.</li>}
                </ul>
              </>
            )}
            <div className="mt-6 text-right"><button onClick={() => setSelected(null)} className="bg-zinc-800 px-4 py-2 rounded">Cerrar</button></div>
          </div>
        </div>
      )}
    </div>
  )
}
