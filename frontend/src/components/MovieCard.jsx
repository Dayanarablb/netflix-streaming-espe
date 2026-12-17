const covers = [
  '/images/amor_de_gata.jpg',
  '/images/money.jpg',
  '/images/true_beauty.jpg',
  '/images/voz_silenciosa.jpg',
  '/images/familia_view_netflix.jpg',
  '/images/tv_logo_netflix.jpg',
  '/images/phone_netflix.jpg'
]

function coverFor(item) {
  const key = Number(item?.id)
  const index = Number.isFinite(key) ? Math.abs(key) % covers.length : 0
  return covers[index]
}

export default function MovieCard({ item, type, onOpen }) {
  const label = type === 'TV Show' ? 'TV SHOW' : 'MOVIE'

  return (
    <button onClick={onOpen} className="group text-left overflow-hidden rounded-lg border border-zinc-800 bg-panel transition duration-300 hover:scale-105 hover:border-netflix hover:shadow-2xl hover:shadow-black/60">
      <div className="relative aspect-[2/3] bg-zinc-900">
        <img src={coverFor(item)} alt={item.title} loading="lazy" className="h-full w-full object-cover transition duration-500 group-hover:brightness-110" />
        <div className="absolute inset-0 bg-gradient-to-t from-black via-black/25 to-transparent" />
        <span className="absolute left-3 top-3 rounded bg-black/70 px-2 py-1 text-[10px] font-bold uppercase tracking-widest text-zinc-200 ring-1 ring-white/10">{label}</span>
        <div className="absolute inset-x-0 bottom-0 p-3">
          <h3 className="line-clamp-2 text-sm font-semibold text-white drop-shadow">{item.title}</h3>
          <p className="mt-1 text-xs text-zinc-300">{item.release_date || 'Sin fecha'}</p>
        </div>
      </div>
    </button>
  )
}

