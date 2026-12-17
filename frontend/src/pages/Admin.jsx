import { useState } from 'react'
import { useAuth0 } from '@auth0/auth0-react'
import { apiFetch } from '../api/client'
import { useAlert } from '../context/AlertContext'

const emptyMovie = { title:'', original_title:'', locale:'', release_date:'', runtime:'', available_globally:true }
const emptyShow = { title:'', original_title:'', locale:'', release_date:'', available_globally:true }
const emptySeason = { title:'', season_number:1, tv_show_id:'', original_title:'', release_date:'', runtime:'' }

export default function Admin() {
  const { getAccessTokenSilently } = useAuth0()
  const { show } = useAlert()
  const [movie, setMovie] = useState(emptyMovie)
  const [movieId, setMovieId] = useState('')
  const [showForm, setShowForm] = useState(emptyShow)
  const [showId, setShowId] = useState('')
  const [season, setSeason] = useState(emptySeason)
  const [seasonId, setSeasonId] = useState('')
  const [tx, setTx] = useState({ tv_show:{ title:'', available_globally:true }, season:{ title:'Temporada 1', season_number:1, runtime:'' } })
  const [txResult, setTxResult] = useState(null)

  const call = async (fn) => {
    try { const token = await getAccessTokenSilently(); return await fn(token) }
    catch (e) { show('error', e.message, e.code); throw e }
  }

  const createMovie = async () => { await call(t => apiFetch('/api/movies', { method:'POST', body: JSON.stringify({ ...movie, runtime: movie.runtime?Number(movie.runtime):null }) }, t)); show('success','Película creada','201') }
  const updateMovie = async () => { await call(t => apiFetch(`/api/movies/${movieId}`, { method:'PUT', body: JSON.stringify({ ...movie, runtime: movie.runtime?Number(movie.runtime):null }) }, t)); show('success','Película actualizada','200') }
  const deleteMovie = async () => { await call(t => apiFetch(`/api/movies/${movieId}`, { method:'DELETE' }, t)); show('success','Película eliminada','204') }

  const createShow = async () => { await call(t => apiFetch('/api/tv-shows', { method:'POST', body: JSON.stringify(showForm) }, t)); show('success','Serie creada','201') }
  const updateShow = async () => { await call(t => apiFetch(`/api/tv-shows/${showId}`, { method:'PUT', body: JSON.stringify(showForm) }, t)); show('success','Serie actualizada','200') }
  const deleteShow = async () => { await call(t => apiFetch(`/api/tv-shows/${showId}`, { method:'DELETE' }, t)); show('success','Serie eliminada','204') }

  const createSeason = async () => { await call(t => apiFetch('/api/seasons', { method:'POST', body: JSON.stringify({ ...season, tv_show_id:Number(season.tv_show_id), season_number:Number(season.season_number), runtime: season.runtime?Number(season.runtime):null }) }, t)); show('success','Temporada creada','201') }
  const updateSeason = async () => { await call(t => apiFetch(`/api/seasons/${seasonId}`, { method:'PUT', body: JSON.stringify({ ...season, tv_show_id:Number(season.tv_show_id), season_number:Number(season.season_number), runtime: season.runtime?Number(season.runtime):null }) }, t)); show('success','Temporada actualizada','200') }
  const deleteSeason = async () => { await call(t => apiFetch(`/api/seasons/${seasonId}`, { method:'DELETE' }, t)); show('success','Temporada eliminada','204') }

  const runTx = async () => {
    setTxResult(null)
    try {
      const token = await getAccessTokenSilently()
      const data = await apiFetch('/api/tv-shows/with-season', { method:'POST', body: JSON.stringify({ tv_show: tx.tv_show, season: { ...tx.season, season_number: Number(tx.season_number), runtime: tx.season.runtime?Number(tx.season.runtime):null } }) }, token)
      setTxResult({ ok:true, data }); show('success', `Transacción ${data.outcome}`, '201')
    } catch (e) { setTxResult({ ok:false, error:e.message, code:e.code, status:e.status }); show('error', e.message, e.code) }
  }

  const Field = ({label, value, onChange, type='text'}) => <label className="block text-sm mb-2"><span className="text-gray-400">{label}</span><input type={type} value={value} onChange={e=>onChange(e.target.value)} className="mt-1 w-full bg-zinc-900 border border-zinc-700 rounded px-3 py-2" /></label>

  return (
    <div className="max-w-7xl mx-auto px-4 py-8 space-y-8">
      <h2 className="text-3xl font-bold">Panel Admin</h2>
      <p className="text-gray-400 text-sm">Acciones protegidas por JWT + RBAC. Rol <span className="text-green-400">admin</span> requerido para POST/PUT/DELETE.</p>

      <section className="bg-panel border border-zinc-800 rounded-lg p-5">
        <h3 className="text-xl font-semibold mb-4">CRUD Películas</h3>
        <div className="grid md:grid-cols-3 gap-3">
          <Field label="Título" value={movie.title} onChange={v=>setMovie({...movie,title:v})} />
          <Field label="Título original" value={movie.original_title} onChange={v=>setMovie({...movie,original_title:v})} />
          <Field label="Locale" value={movie.locale} onChange={v=>setMovie({...movie,locale:v})} />
          <Field label="Fecha estreno (YYYY-MM-DD)" value={movie.release_date} onChange={v=>setMovie({...movie,release_date:v||null})} />
          <Field label="Runtime" value={movie.runtime} onChange={v=>setMovie({...movie,runtime:v})} />
          <Field label="ID (editar/eliminar)" value={movieId} onChange={setMovieId} />
        </div>
        <div className="flex gap-2 mt-4 flex-wrap"><button onClick={createMovie} className="bg-netflix px-4 py-2 rounded">Crear</button><button onClick={updateMovie} className="bg-zinc-700 px-4 py-2 rounded">Actualizar</button><button onClick={deleteMovie} className="bg-zinc-800 px-4 py-2 rounded">Eliminar</button></div>
      </section>

      <section className="bg-panel border border-zinc-800 rounded-lg p-5">
        <h3 className="text-xl font-semibold mb-4">CRUD Series</h3>
        <div className="grid md:grid-cols-3 gap-3">
          <Field label="Título" value={showForm.title} onChange={v=>setShowForm({...showForm,title:v})} />
          <Field label="Título original" value={showForm.original_title} onChange={v=>setShowForm({...showForm,original_title:v})} />
          <Field label="Locale" value={showForm.locale} onChange={v=>setShowForm({...showForm,locale:v})} />
          <Field label="Fecha estreno" value={showForm.release_date} onChange={v=>setShowForm({...showForm,release_date:v||null})} />
          <Field label="ID (editar/eliminar)" value={showId} onChange={setShowId} />
        </div>
        <div className="flex gap-2 mt-4 flex-wrap"><button onClick={createShow} className="bg-netflix px-4 py-2 rounded">Crear</button><button onClick={updateShow} className="bg-zinc-700 px-4 py-2 rounded">Actualizar</button><button onClick={deleteShow} className="bg-zinc-800 px-4 py-2 rounded">Eliminar</button></div>
      </section>

      <section className="bg-panel border border-zinc-800 rounded-lg p-5">
        <h3 className="text-xl font-semibold mb-4">CRUD Temporadas</h3>
        <div className="grid md:grid-cols-3 gap-3">
          <Field label="Título temporada" value={season.title} onChange={v=>setSeason({...season,title:v})} />
          <Field label="Número temporada" value={season.season_number} onChange={v=>setSeason({...season,season_number:v})} />
          <Field label="TV Show ID" value={season.tv_show_id} onChange={v=>setSeason({...season,tv_show_id:v})} />
          <Field label="Runtime" value={season.runtime} onChange={v=>setSeason({...season,runtime:v})} />
          <Field label="ID (editar/eliminar)" value={seasonId} onChange={setSeasonId} />
        </div>
        <div className="flex gap-2 mt-4 flex-wrap"><button onClick={createSeason} className="bg-netflix px-4 py-2 rounded">Crear</button><button onClick={updateSeason} className="bg-zinc-700 px-4 py-2 rounded">Actualizar</button><button onClick={deleteSeason} className="bg-zinc-800 px-4 py-2 rounded">Eliminar</button></div>
      </section>

      <section className="bg-panel border border-zinc-800 rounded-lg p-5">
        <h3 className="text-xl font-semibold mb-2">Transacción ACID: Serie + Primera Temporada</h3>
        <p className="text-gray-400 text-sm mb-4">Prueba COMMIT con season_number &gt;= 1. Prueba ROLLBACK con season_number = 0 (la serie no debe quedar creada).</p>
        <div className="grid md:grid-cols-3 gap-3">
          <Field label="Título serie" value={tx.tv_show.title} onChange={v=>setTx({...tx,tv_show:{...tx.tv_show,title:v}})} />
          <Field label="Título temporada" value={tx.season.title} onChange={v=>setTx({...tx,season:{...tx.season,title:v}})} />
          <Field label="Número temporada" value={tx.season.season_number} onChange={v=>setTx({...tx,season:{...tx.season,season_number:v}})} />
        </div>
        <button onClick={runTx} className="mt-4 bg-netflix px-4 py-2 rounded">Ejecutar transacción</button>
        {txResult && (
          <div className={`mt-4 p-4 rounded border ${txResult.ok ? 'bg-green-950/50 border-green-600' : 'bg-red-950/50 border-red-600'}`}>
            <div className="font-bold mb-2">{txResult.ok ? `Resultado: ${txResult.data.outcome}` : `Resultado: ROLLBACK / ERROR (${txResult.code || txResult.status})`}</div>
            <pre className="text-xs whitespace-pre-wrap overflow-auto">{JSON.stringify(txResult.ok ? txResult.data : txResult, null, 2)}</pre>
          </div>
        )}
      </section>
    </div>
  )
}

