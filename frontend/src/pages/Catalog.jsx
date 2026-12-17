import { useEffect, useState } from 'react'
import { useAuth0 } from '@auth0/auth0-react'
import { apiFetch } from '../api/client'
import { useAlert } from '../context/AlertContext'
import MovieCard from '../components/MovieCard'

const MOVIES_PER_PAGE = 12
const SHOWS_PER_PAGE = 12

function Pagination({ page, totalPages, onPrev, onNext }) {
  return (
    <div className="mt-5 flex items-center justify-end gap-3 text-sm">
      <button onClick={onPrev} disabled={page <= 1} className="rounded border border-zinc-700 bg-zinc-900 px-4 py-2 text-zinc-200 transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-40">Anterior</button>
      <span className="min-w-28 text-center text-zinc-400">Página {page} de {totalPages}</span>
      <button onClick={onNext} disabled={page >= totalPages} className="rounded border border-zinc-700 bg-zinc-900 px-4 py-2 text-zinc-200 transition hover:bg-zinc-800 disabled:cursor-not-allowed disabled:opacity-40">Siguiente</button>
    </div>
  )
}

export default function Catalog() {
  const { getAccessTokenSilently, isAuthenticated, loginWithRedirect } = useAuth0()
  const { show } = useAlert()
  const [q, setQ] = useState('')
  const [moviePage, setMoviePage] = useState(1)
  const [showPage, setShowPage] = useState(1)
  const [movies, setMovies] = useState([])
  const [shows, setShows] = useState([])
  const [movieTotal, setMovieTotal] = useState(0)
  const [showTotal, setShowTotal] = useState(0)
  const [selected, setSelected] = useState(null)
  const [loading, setLoading] = useState(false)

  useEffect(() => {
    if (!isAuthenticated) return
    let cancelled = false
    ;(async () => {
      setLoading(true)
      try {
        const token = await getAccessTokenSilently()
        const [m, s] = await Promise.all([
          apiFetch(`/api/movies?title=${encodeURIComponent(q)}&page=${moviePage}&per_page=${MOVIES_PER_PAGE}`, {}, token),
          apiFetch(`/api/tv-shows?title=${encodeURIComponent(q)}`, {}, token)
        ])
        if (cancelled) return
        const movieItems = m.items || []
        const showItems = s || []
        setMovies(movieItems)
        setMovieTotal(Number(m.total ?? movieItems.length))
        setShows(showItems)
        setShowTotal(showItems.length)
      } catch (e) {
        if (!cancelled) show('error', e.message, e.code)
      } finally {
        if (!cancelled) setLoading(false)
      }
    })()
    return () => { cancelled = true }
  }, [isAuthenticated, q, moviePage])

  const openMovie = async (id) => {
    try { const token = await getAccessTokenSilently(); const data = await apiFetch(`/api/movies/${id}`, {}, token); setSelected({ type: 'movie', data }) } catch (e) { show('error', e.message, e.code) }
  }
  const openShow = async (id) => {
    try { const token = await getAccessTokenSilently(); const data = await apiFetch(`/api/tv-shows/${id}`, {}, token); setSelected({ type: 'show', data }) } catch (e) { show('error', e.message, e.code) }
  }

  const onSearchChange = (value) => {
    setQ(value)
    setMoviePage(1)
    setShowPage(1)
  }

  if (!isAuthenticated) {
    return <div className="max-w-4xl mx-auto px-4 py-20 text-center">
      <h1 className="text-5xl font-black mb-4">Películas y series.</h1>
      <p className="text-gray-300 mb-8">Inicia sesión con Google/Auth0 para consumir la API protegida con JWT.</p>
      <button onClick={() => loginWithRedirect()} className="bg-netflix px-6 py-3 rounded font-semibold">Iniciar sesión</button>
    </div>
  }

  const movieTotalPages = Math.max(1, Math.ceil(movieTotal / MOVIES_PER_PAGE))
  const showTotalPages = Math.max(1, Math.ceil(showTotal / SHOWS_PER_PAGE))
  const visibleShows = shows.slice((showPage - 1) * SHOWS_PER_PAGE, showPage * SHOWS_PER_PAGE)

  return (
    <div className="max-w-7xl mx-auto px-4 py-8">
      <div className="flex gap-3 mb-6 flex-wrap">
        <input value={q} onChange={e => onSearchChange(e.target.value)} placeholder="Buscar por título..." className="bg-zinc-900 border border-zinc-700 rounded px-4 py-2 flex-1 min-w-60" />
        {loading && <span className="self-center text-sm text-zinc-400">Cargando...</span>}
      </div>

      <div className="mb-10">
        <div className="mb-4 flex items-end justify-between gap-4">
          <h2 className="text-2xl font-bold">Películas</h2>
          <span className="text-sm text-zinc-400">{movieTotal} resultado{movieTotal === 1 ? '' : 's'}</span>
        </div>
        <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
          {movies.map(m => <MovieCard key={`movie-${m.id}`} item={m} type="Movie" onOpen={() => openMovie(m.id)} />)}
        </div>
        {!movies.length && !loading && <p className="mt-4 text-sm text-zinc-400">No se encontraron películas.</p>}
        <Pagination page={moviePage} totalPages={movieTotalPages} onPrev={() => setMoviePage(p => Math.max(1, p - 1))} onNext={() => setMoviePage(p => Math.min(movieTotalPages, p + 1))} />
      </div>

      <div>
        <div className="mb-4 flex items-end justify-between gap-4">
          <h2 className="text-2xl font-bold">Series</h2>
          <span className="text-sm text-zinc-400">{showTotal} resultado{showTotal === 1 ? '' : 's'}</span>
        </div>
        <div className="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
          {visibleShows.map(s => <MovieCard key={`show-${s.id}`} item={s} type="TV Show" onOpen={() => openShow(s.id)} />)}
        </div>
        {!visibleShows.length && !loading && <p className="mt-4 text-sm text-zinc-400">No se encontraron series.</p>}
        <Pagination page={showPage} totalPages={showTotalPages} onPrev={() => setShowPage(p => Math.max(1, p - 1))} onNext={() => setShowPage(p => Math.min(showTotalPages, p + 1))} />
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

