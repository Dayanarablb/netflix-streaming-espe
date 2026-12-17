export default function MovieCard({ item, type, onOpen }) {
  return (
    <button onClick={onOpen} className="text-left bg-panel rounded-lg overflow-hidden border border-zinc-800 hover:border-netflix hover:scale-[1.01] transition">
      <div className="h-40 bg-gradient-to-br from-zinc-700 to-black flex items-end p-4">
        <span className="text-xs uppercase tracking-widest text-gray-300">{type}</span>
      </div>
      <div className="p-3">
        <h3 className="font-semibold text-sm line-clamp-2">{item.title}</h3>
        <p className="text-xs text-gray-400 mt-1">{item.release_date || 'Sin fecha'}</p>
      </div>
    </button>
  )
}
