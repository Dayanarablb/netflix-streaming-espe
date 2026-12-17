import { useAlert } from '../context/AlertContext'

export default function AlertBanner() {
  const { alert, clear } = useAlert()
  if (!alert) return null
  const colors = { error: 'bg-red-900/80 border-red-500 text-red-100', success: 'bg-green-900/80 border-green-500 text-green-100', info: 'bg-blue-900/80 border-blue-500 text-blue-100' }
  return (
    <div className={`max-w-7xl mx-auto mt-4 px-4`}>
      <div className={`border px-4 py-3 rounded flex justify-between gap-4 ${colors[alert.type] || colors.info}`}>
        <div><span className="font-semibold">{alert.code ? `[${alert.code}] ` : ''}</span>{alert.message}</div>
        <button onClick={clear} className="text-sm underline">Cerrar</button>
      </div>
    </div>
  )
}
