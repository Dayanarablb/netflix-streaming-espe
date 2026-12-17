import { useEffect, useState } from 'react'
import { useAuth0 } from '@auth0/auth0-react'
import { apiFetch } from '../api/client'
import { useAlert } from '../context/AlertContext'

export default function Stats() {
  const { getAccessTokenSilently, isAuthenticated } = useAuth0()
  const { show } = useAlert()
  const [stats, setStats] = useState(null)

  useEffect(() => { (async () => {
    if (!isAuthenticated) return
    try { const token = await getAccessTokenSilently(); setStats(await apiFetch('/api/stats/view-summary', {}, token)) }
    catch (e) { show('error', e.message, e.code) }
  })() }, [isAuthenticated])

  if (!isAuthenticated) return <div className="p-8 text-gray-300">Inicia sesión para ver estadísticas.</div>
  if (!stats) return <div className="p-8 text-gray-300">Cargando estadísticas...</div>

  const cards = [
    ['Registros', stats.total_records],
    ['Vistas totales', stats.total_views],
    ['Horas vistas', stats.total_hours_viewed],
  ]

  return (
    <div className="max-w-7xl mx-auto px-4 py-8">
      <h2 className="text-3xl font-bold mb-6">Estadísticas de view_summary</h2>
      <div className="grid md:grid-cols-3 gap-4 mb-8">
        {cards.map(([label, value]) => (
          <div key={label} className="bg-panel border border-zinc-800 rounded-lg p-5">
            <div className="text-gray-400 text-sm">{label}</div>
            <div className="text-3xl font-bold mt-2">{Number(value).toLocaleString()}</div>
          </div>
        ))}
      </div>
      <div className="bg-panel border border-zinc-800 rounded-lg overflow-hidden">
        <div className="px-4 py-3 border-b border-zinc-800 font-semibold">Top títulos</div>
        <table className="w-full text-sm">
          <thead className="text-gray-400"><tr><th className="text-left p-3">Título</th><th className="text-left p-3">Tipo</th><th className="text-left p-3">Vistas</th><th className="text-left p-3">Horas</th><th className="text-left p-3">Rank</th></tr></thead>
          <tbody>
            {stats.top_titles?.map((t, i) => (
              <tr key={i} className="border-t border-zinc-800"><td className="p-3">{t.title}</td><td className="p-3">{t.kind}</td><td className="p-3">{Number(t.views).toLocaleString()}</td><td className="p-3">{Number(t.hours_viewed).toLocaleString()}</td><td className="p-3">{t.best_rank ?? '-'}</td></tr>
            ))}
          </tbody>
        </table>
      </div>
    </div>
  )
}
