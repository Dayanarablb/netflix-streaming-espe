import { useEffect, useState } from 'react'
import { useAuth0 } from '@auth0/auth0-react'
import { apiFetch } from '../api/client'
import { useAlert } from '../context/AlertContext'

const emptyMovie = { title: '', original_title: '', locale: '', release_date: '', runtime: '', available_globally: true }
const emptyShow = { title: '', original_title: '', locale: '', release_date: '', available_globally: true }
const emptySeason = { title: '', season_number: 1, tv_show_id: '', original_title: '', release_date: '', runtime: '' }
const MOVIES_PER_PAGE = 8
const SHOWS_PER_PAGE = 8

function Field({ label, value, onChange, type = 'text', placeholder = '' }) {
  return (
    <label className="block text-sm">
      <span className="text-gray-400">{label}</span>
      <input type={type} value={value ?? ''} placeholder={placeholder} onChange={e => onChange(e.target.value)} className="mt-1 w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 text-white outline-none focus:border-[#E50914]" />
    </label>
  )
}

function Pagination({ page, totalPages, onPrev, onNext }) {
  return (
    <div className="mt-4 flex items-center justify-end gap-3 text-sm">
      <button onClick={onPrev} disabled={page <= 1} className="rounded border border-neutral-700 bg-neutral-900 px-4 py-2 text-zinc-200 transition hover:bg-neutral-800 disabled:cursor-not-allowed disabled:opacity-40">Anterior</button>
      <span className="min-w-28 text-center text-zinc-400">Página {page} de {totalPages}</span>
      <button onClick={onNext} disabled={page >= totalPages} className="rounded border border-neutral-700 bg-neutral-900 px-4 py-2 text-zinc-200 transition hover:bg-neutral-800 disabled:cursor-not-allowed disabled:opacity-40">Siguiente</button>
    </div>
  )
}

export default function Admin() {
  const { getAccessTokenSilently } = useAuth0()
  const { show } = useAlert()

  const [movie, setMovie] = useState(emptyMovie)
  const [movieId, setMovieId] = useState('')
  const [movieQuery, setMovieQuery] = useState('')
  const [moviePage, setMoviePage] = useState(1)
  const [movies, setMovies] = useState([])
  const [movieTotal, setMovieTotal] = useState(0)
  const [moviesLoading, setMoviesLoading] = useState(false)

  const [showForm, setShowForm] = useState(emptyShow)
  const [showId, setShowId] = useState('')
  const [showQuery, setShowQuery] = useState('')
  const [showPage, setShowPage] = useState(1)
  const [shows, setShows] = useState([])
  const [showsLoading, setShowsLoading] = useState(false)

  const [season, setSeason] = useState(emptySeason)
  const [seasonId, setSeasonId] = useState('')

  const [tx, setTx] = useState({ tv_show: { title: '', original_title: '', locale: '', release_date: '', available_globally: true }, season: { title: 'Temporada 1', season_number: 1, runtime: '' } })
  const [txResult, setTxResult] = useState(null)

  const call = async (fn) => {
    try { const token = await getAccessTokenSilently(); return await fn(token) }
    catch (e) { show('error', e.message, e.code); throw e }
  }

  const loadMovies = async () => {
    setMoviesLoading(true)
    try {
      const token = await getAccessTokenSilently()
      const data = await apiFetch(`/api/movies?title=${encodeURIComponent(movieQuery)}&page=${moviePage}&per_page=${MOVIES_PER_PAGE}`, {}, token)
      const items = data.items || []
      const total = Number(data.total ?? items.length)
      const totalPages = Math.max(1, Math.ceil(total / MOVIES_PER_PAGE))
      if (moviePage > totalPages && total > 0) { setMoviePage(totalPages); return }
      setMovies(items)
      setMovieTotal(total)
    } catch (e) { show('error', e.message, e.code) }
    finally { setMoviesLoading(false) }
  }

  const loadShows = async () => {
    setShowsLoading(true)
    try {
      const token = await getAccessTokenSilently()
      const data = await apiFetch(`/api/tv-shows?title=${encodeURIComponent(showQuery)}`, {}, token)
      const items = Array.isArray(data) ? data : []
      setShows(items)
      const totalPages = Math.max(1, Math.ceil(items.length / SHOWS_PER_PAGE))
      if (showPage > totalPages) setShowPage(totalPages)
    } catch (e) { show('error', e.message, e.code) }
    finally { setShowsLoading(false) }
  }

  useEffect(() => { loadMovies() }, [moviePage, movieQuery])
  useEffect(() => { loadShows() }, [showQuery])

  const moviePayload = (value) => ({
    title: value.title,
    original_title: value.original_title || null,
    locale: value.locale || null,
    release_date: value.release_date || null,
    runtime: value.runtime === '' || value.runtime === null ? null : Number(value.runtime),
    available_globally: Boolean(value.available_globally)
  })
  const showPayload = (value) => ({
    title: value.title,
    original_title: value.original_title || null,
    locale: value.locale || null,
    release_date: value.release_date || null,
    available_globally: Boolean(value.available_globally)
  })

  const createMovie = async () => { await call(t => apiFetch('/api/movies', { method: 'POST', body: JSON.stringify(moviePayload(movie)) }, t)); show('success', 'Película creada', '201'); setMovie(emptyMovie); await loadMovies() }
  const updateMovie = async () => {
    if (!movieId) { show('error', 'Selecciona una película para editar', 'VALIDATION'); return }
    await call(t => apiFetch(`/api/movies/${movieId}`, { method: 'PUT', body: JSON.stringify(moviePayload(movie)) }, t)); show('success', 'Película actualizada', '200'); await loadMovies()
  }
  const deleteMovie = async (id) => {
    if (!window.confirm(`¿Eliminar la película #${id}? Esta acción no se puede deshacer.`)) return
    await call(t => apiFetch(`/api/movies/${id}`, { method: 'DELETE' }, t))
    show('success', 'Película eliminada', '204')
    if (String(movieId) === String(id)) { setMovieId(''); setMovie(emptyMovie) }
    await loadMovies()
  }
  const editMovie = (item) => {
    setMovieId(String(item.id))
    setMovie({ title: item.title || '', original_title: item.original_title || '', locale: item.locale || '', release_date: item.release_date || '', runtime: item.runtime ?? '', available_globally: item.available_globally ?? true })
    window.scrollTo({ top: 0, behavior: 'smooth' })
  }

  const createShow = async () => { await call(t => apiFetch('/api/tv-shows', { method: 'POST', body: JSON.stringify(showPayload(showForm)) }, t)); show('success', 'Serie creada', '201'); setShowForm(emptyShow); setShowPage(1); await loadShows() }
  const updateShow = async () => {
    if (!showId) { show('error', 'Selecciona una serie para editar', 'VALIDATION'); return }
    await call(t => apiFetch(`/api/tv-shows/${showId}`, { method: 'PUT', body: JSON.stringify(showPayload(showForm)) }, t)); show('success', 'Serie actualizada', '200'); await loadShows()
  }
  const deleteShow = async (id) => {
    if (!window.confirm(`¿Eliminar la serie #${id}? Esta acción no se puede deshacer.`)) return
    await call(t => apiFetch(`/api/tv-shows/${id}`, { method: 'DELETE' }, t))
    show('success', 'Serie eliminada', '204')
    if (String(showId) === String(id)) { setShowId(''); setShowForm(emptyShow) }
    await loadShows()
  }
  const editShow = (item) => {
    setShowId(String(item.id))
    setShowForm({ title: item.title || '', original_title: item.original_title || '', locale: item.locale || '', release_date: item.release_date || '', available_globally: item.available_globally ?? true })
  }

  const createSeason = async () => { await call(t => apiFetch('/api/seasons', { method: 'POST', body: JSON.stringify({ ...season, tv_show_id: Number(season.tv_show_id), season_number: Number(season.season_number), runtime: season.runtime ? Number(season.runtime) : null }) }, t)); show('success', 'Temporada creada', '201') }
  const updateSeason = async () => { await call(t => apiFetch(`/api/seasons/${seasonId}`, { method: 'PUT', body: JSON.stringify({ ...season, tv_show_id: Number(season.tv_show_id), season_number: Number(season.season_number), runtime: season.runtime ? Number(season.runtime) : null }) }, t)); show('success', 'Temporada actualizada', '200') }
  const deleteSeason = async () => { await call(t => apiFetch(`/api/seasons/${seasonId}`, { method: 'DELETE' }, t)); show('success', 'Temporada eliminada', '204') }

  const runTx = async () => {
    setTxResult(null)
    try {
      const token = await getAccessTokenSilently()
      const data = await apiFetch('/api/tv-shows/with-season', { method: 'POST', body: JSON.stringify({ tv_show: { ...tx.tv_show, release_date: tx.tv_show.release_date || null }, season: { ...tx.season, season_number: Number(tx.season.season_number), runtime: tx.season.runtime ? Number(tx.season.runtime) : null } }) }, token)
      setTxResult({ ok: true, data }); show('success', `Transacción ${data.outcome}`, '201'); await loadShows()
    } catch (e) { setTxResult({ ok: false, error: e.message, code: e.code, status: e.status }); show('error', e.message, e.code) }
  }

  const movieTotalPages = Math.max(1, Math.ceil(movieTotal / MOVIES_PER_PAGE))
  const showTotalPages = Math.max(1, Math.ceil(shows.length / SHOWS_PER_PAGE))
  const visibleShows = shows.slice((showPage - 1) * SHOWS_PER_PAGE, showPage * SHOWS_PER_PAGE)

  return (
    <div className="mx-auto max-w-7xl space-y-8 px-4 py-8">
      <div>
        <h2 className="text-3xl font-bold">Panel Admin</h2>
        <p className="mt-1 text-sm text-gray-400">Acciones protegidas por JWT + RBAC. Rol <span className="text-green-400">admin</span> requerido para POST/PUT/DELETE.</p>
      </div>

      <section className="rounded-lg border border-neutral-800 bg-neutral-900 p-5">
        <div className="mb-4 flex flex-wrap items-end justify-between gap-4">
          <div>
            <h3 className="text-xl font-semibold">CRUD Películas</h3>
            <p className="text-sm text-gray-400">Crea, busca, edita o elimina películas.</p>
          </div>
          <div className="w-full max-w-sm">
            <label className="block text-sm"><span className="text-gray-400">Buscar por título</span>
              <input value={movieQuery} onChange={e => { setMovieQuery(e.target.value); setMoviePage(1) }} placeholder="Ej. Matrix" className="mt-1 w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 outline-none focus:border-[#E50914]" />
            </label>
          </div>
        </div>

        <div className="grid gap-3 md:grid-cols-3">
          <Field label="Título" value={movie.title} onChange={v => setMovie({ ...movie, title: v })} />
          <Field label="Título original" value={movie.original_title} onChange={v => setMovie({ ...movie, original_title: v })} />
          <Field label="Locale" value={movie.locale} onChange={v => setMovie({ ...movie, locale: v })} placeholder="en" />
          <Field label="Fecha estreno (YYYY-MM-DD)" value={movie.release_date} onChange={v => setMovie({ ...movie, release_date: v })} placeholder="2024-01-01" />
          <Field label="Runtime (min)" value={movie.runtime} onChange={v => setMovie({ ...movie, runtime: v })} />
          <Field label="ID (seleccionado para editar)" value={movieId} onChange={setMovieId} placeholder="Se llena al pulsar Editar" />
        </div>
        <div className="mt-4 flex flex-wrap gap-2">
          <button onClick={createMovie} className="rounded bg-[#E50914] px-4 py-2 font-semibold hover:bg-red-700">Crear</button>
          <button onClick={updateMovie} className="rounded bg-neutral-700 px-4 py-2 font-semibold hover:bg-neutral-600">Actualizar</button>
          <button onClick={() => { setMovie(emptyMovie); setMovieId('') }} className="rounded border border-neutral-700 px-4 py-2 hover:bg-neutral-800">Limpiar</button>
        </div>

        <div className="mt-6 overflow-x-auto rounded-lg border border-neutral-800">
          <table className="min-w-full text-sm">
            <thead className="bg-black/40 text-left text-gray-300">
              <tr>
                <th className="p-3">ID</th><th className="p-3">Título</th><th className="p-3">Título original</th><th className="p-3">Locale</th><th className="p-3">Fecha estreno</th><th className="p-3">Runtime</th><th className="p-3">Acciones</th>
              </tr>
            </thead>
            <tbody>
              {movies.map(item => (
                <tr key={item.id} className="border-t border-neutral-800 hover:bg-neutral-800/40">
                  <td className="p-3 text-gray-400">{item.id}</td>
                  <td className="p-3 font-medium">{item.title}</td>
                  <td className="p-3 text-gray-300">{item.original_title || '-'}</td>
                  <td className="p-3 text-gray-300">{item.locale || '-'}</td>
                  <td className="p-3 text-gray-300">{item.release_date || '-'}</td>
                  <td className="p-3 text-gray-300">{item.runtime ?? '-'}</td>
                  <td className="p-3">
                    <div className="flex gap-2">
                      <button onClick={() => editMovie(item)} className="rounded bg-neutral-700 px-3 py-1.5 text-xs font-semibold hover:bg-neutral-600">Editar</button>
                      <button onClick={() => deleteMovie(item.id)} className="rounded bg-red-900/70 px-3 py-1.5 text-xs font-semibold text-red-100 hover:bg-red-800">Eliminar</button>
                    </div>
                  </td>
                </tr>
              ))}
              {!movies.length && !moviesLoading && <tr><td colSpan="7" className="p-4 text-center text-gray-400">No se encontraron películas.</td></tr>}
              {moviesLoading && <tr><td colSpan="7" className="p-4 text-center text-gray-400">Cargando películas...</td></tr>}
            </tbody>
          </table>
        </div>
        <Pagination page={moviePage} totalPages={movieTotalPages} onPrev={() => setMoviePage(p => Math.max(1, p - 1))} onNext={() => setMoviePage(p => Math.min(movieTotalPages, p + 1))} />
      </section>

      <section className="rounded-lg border border-neutral-800 bg-neutral-900 p-5">
        <div className="mb-4 flex flex-wrap items-end justify-between gap-4">
          <div>
            <h3 className="text-xl font-semibold">CRUD Series</h3>
            <p className="text-sm text-gray-400">Crea, busca, edita o elimina series.</p>
          </div>
          <div className="w-full max-w-sm">
            <label className="block text-sm"><span className="text-gray-400">Buscar por título</span>
              <input value={showQuery} onChange={e => { setShowQuery(e.target.value); setShowPage(1) }} placeholder="Ej. Dark" className="mt-1 w-full rounded border border-neutral-700 bg-neutral-950 px-3 py-2 outline-none focus:border-[#E50914]" />
            </label>
          </div>
        </div>

        <div className="grid gap-3 md:grid-cols-3">
          <Field label="Título" value={showForm.title} onChange={v => setShowForm({ ...showForm, title: v })} />
          <Field label="Título original" value={showForm.original_title} onChange={v => setShowForm({ ...showForm, original_title: v })} />
          <Field label="Locale" value={showForm.locale} onChange={v => setShowForm({ ...showForm, locale: v })} placeholder="en" />
          <Field label="Fecha estreno (YYYY-MM-DD)" value={showForm.release_date} onChange={v => setShowForm({ ...showForm, release_date: v })} placeholder="2024-01-01" />
          <Field label="ID (seleccionado para editar)" value={showId} onChange={setShowId} placeholder="Se llena al pulsar Editar" />
        </div>
        <div className="mt-4 flex flex-wrap gap-2">
          <button onClick={createShow} className="rounded bg-[#E50914] px-4 py-2 font-semibold hover:bg-red-700">Crear</button>
          <button onClick={updateShow} className="rounded bg-neutral-700 px-4 py-2 font-semibold hover:bg-neutral-600">Actualizar</button>
          <button onClick={() => { setShowForm(emptyShow); setShowId('') }} className="rounded border border-neutral-700 px-4 py-2 hover:bg-neutral-800">Limpiar</button>
        </div>

        <div className="mt-6 overflow-x-auto rounded-lg border border-neutral-800">
          <table className="min-w-full text-sm">
            <thead className="bg-black/40 text-left text-gray-300">
              <tr>
                <th className="p-3">ID</th><th className="p-3">Título</th><th className="p-3">Título original</th><th className="p-3">Locale</th><th className="p-3">Fecha estreno</th><th className="p-3">Acciones</th>
              </tr>
            </thead>
            <tbody>
              {visibleShows.map(item => (
                <tr key={item.id} className="border-t border-neutral-800 hover:bg-neutral-800/40">
                  <td className="p-3 text-gray-400">{item.id}</td>
                  <td className="p-3 font-medium">{item.title}</td>
                  <td className="p-3 text-gray-300">{item.original_title || '-'}</td>
                  <td className="p-3 text-gray-300">{item.locale || '-'}</td>
                  <td className="p-3 text-gray-300">{item.release_date || '-'}</td>
                  <td className="p-3">
                    <div className="flex gap-2">
                      <button onClick={() => editShow(item)} className="rounded bg-neutral-700 px-3 py-1.5 text-xs font-semibold hover:bg-neutral-600">Editar</button>
                      <button onClick={() => deleteShow(item.id)} className="rounded bg-red-900/70 px-3 py-1.5 text-xs font-semibold text-red-100 hover:bg-red-800">Eliminar</button>
                    </div>
                  </td>
                </tr>
              ))}
              {!visibleShows.length && !showsLoading && <tr><td colSpan="6" className="p-4 text-center text-gray-400">No se encontraron series.</td></tr>}
              {showsLoading && <tr><td colSpan="6" className="p-4 text-center text-gray-400">Cargando series...</td></tr>}
            </tbody>
          </table>
        </div>
        <Pagination page={Math.min(showPage, showTotalPages)} totalPages={showTotalPages} onPrev={() => setShowPage(p => Math.max(1, p - 1))} onNext={() => setShowPage(p => Math.min(showTotalPages, p + 1))} />
      </section>

      <section className="rounded-lg border border-neutral-800 bg-neutral-900 p-5">
        <h3 className="mb-4 text-xl font-semibold">CRUD Temporadas</h3>
        <div className="grid gap-3 md:grid-cols-3">
          <Field label="Título temporada" value={season.title} onChange={v => setSeason({ ...season, title: v })} />
          <Field label="Número temporada" value={season.season_number} onChange={v => setSeason({ ...season, season_number: v })} />
          <Field label="TV Show ID" value={season.tv_show_id} onChange={v => setSeason({ ...season, tv_show_id: v })} />
          <Field label="Runtime" value={season.runtime} onChange={v => setSeason({ ...season, runtime: v })} />
          <Field label="ID (editar/eliminar)" value={seasonId} onChange={setSeasonId} />
        </div>
        <div className="mt-4 flex flex-wrap gap-2">
          <button onClick={createSeason} className="rounded bg-[#E50914] px-4 py-2 font-semibold hover:bg-red-700">Crear</button>
          <button onClick={updateSeason} className="rounded bg-neutral-700 px-4 py-2 font-semibold hover:bg-neutral-600">Actualizar</button>
          <button onClick={deleteSeason} className="rounded bg-neutral-800 px-4 py-2 font-semibold hover:bg-neutral-700">Eliminar</button>
        </div>
      </section>

      <section className="rounded-lg border border-neutral-800 bg-neutral-900 p-5">
        <h3 className="mb-2 text-xl font-semibold">Transacción ACID: Serie + Primera Temporada</h3>
        <p className="mb-4 text-sm text-gray-400">Prueba COMMIT con season_number &gt;= 1. Prueba ROLLBACK con season_number = 0 (la serie no debe quedar creada).</p>
        <div className="grid gap-3 md:grid-cols-3">
          <Field label="Título serie" value={tx.tv_show.title} onChange={v => setTx({ ...tx, tv_show: { ...tx.tv_show, title: v } })} />
          <Field label="Título temporada" value={tx.season.title} onChange={v => setTx({ ...tx, season: { ...tx.season, title: v } })} />
          <Field label="Número temporada" value={tx.season.season_number} onChange={v => setTx({ ...tx, season: { ...tx.season, season_number: v } })} />
        </div>
        <button onClick={runTx} className="mt-4 rounded bg-[#E50914] px-4 py-2 font-semibold hover:bg-red-700">Ejecutar transacción</button>
        {txResult && (
          <div className={`mt-4 rounded border p-4 ${txResult.ok ? 'border-green-600 bg-green-950/50' : 'border-red-600 bg-red-950/50'}`}>
            <div className="mb-2 font-bold">{txResult.ok ? `Resultado: ${txResult.data.outcome}` : `Resultado: ROLLBACK / ERROR (${txResult.code || txResult.status})`}</div>
            <pre className="overflow-auto whitespace-pre-wrap text-xs">{JSON.stringify(txResult.ok ? txResult.data : txResult, null, 2)}</pre>
          </div>
        )}
      </section>
    </div>
  )
}
