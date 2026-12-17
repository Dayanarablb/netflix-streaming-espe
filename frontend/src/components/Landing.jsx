import { useEffect, useRef, useState } from 'react'
import { useAuth0 } from '@auth0/auth0-react'

const heroImages = [
  { src: '/images/familia_view_netflix.jpg', position: 'center 35%' },
  { src: '/images/tv_logo_netflix.jpg', position: 'center 40%' },
  { src: '/images/phone_netflix.jpg', position: 'center 30%' }
]

const posters = [
  { src: '/images/amor_de_gata.jpg', title: 'Amor de Gata' },
  { src: '/images/money.jpg', title: 'Money' },
  { src: '/images/true_beauty.jpg', title: 'True Beauty' },
  { src: '/images/voz_silenciosa.jpg', title: 'A Silent Voice' }
]

export default function Landing() {
  const { loginWithRedirect } = useAuth0()
  const [active, setActive] = useState(0)
  const rowRef = useRef(null)

  useEffect(() => {
    const timer = setInterval(() => setActive(current => (current + 1) % heroImages.length), 5500)
    return () => clearInterval(timer)
  }, [])

  const scrollRow = direction => {
    const row = rowRef.current
    if (!row) return
    row.scrollBy({ left: direction * row.clientWidth * 0.8, behavior: 'smooth' })
  }

  return (
    <main className="relative bg-neutral-950">
      <section className="relative flex min-h-screen items-center overflow-hidden text-center">
        <div className="absolute inset-0">
          {heroImages.map((image, index) => (
            <img
              key={image.src}
              src={image.src}
              alt=""
              aria-hidden="true"
              className={`absolute inset-0 h-full w-full object-cover transition-opacity duration-1000 ease-in-out ${index === active ? 'opacity-100' : 'opacity-0'}`}
              style={{ objectPosition: image.position }}
            />
          ))}
          <div className="absolute inset-0 bg-gradient-to-r from-neutral-950 via-neutral-950/70 to-neutral-950/30" />
          <div className="absolute inset-0 bg-gradient-to-t from-neutral-950 via-neutral-950/35 to-transparent" />
          <div className="absolute inset-0 bg-neutral-950/20" />
        </div>

        <div className="relative z-10 w-full max-w-7xl mx-auto px-6 md:px-10 lg:px-16 pb-32 md:pb-40">
          <div className="mx-auto flex max-w-4xl flex-col items-center">
            <p className="mb-4 text-xs md:text-sm font-bold uppercase tracking-[0.35em] text-netflix">Netflix ESPE</p>
            <h1 className="text-4xl sm:text-5xl md:text-6xl lg:text-7xl font-black leading-[1.05] tracking-tight text-white drop-shadow-2xl">
              Películas y series en un solo lugar.
            </h1>
            <p className="mx-auto mt-6 max-w-2xl text-base md:text-xl leading-relaxed text-zinc-200 drop-shadow-lg">
              Explora el catálogo, consulta estadísticas en tiempo real y gestiona contenido de forma segura.
            </p>
            <button
              type="button"
              onClick={() => loginWithRedirect()}
              className="mt-8 rounded bg-netflix px-8 py-3 text-lg font-bold text-white shadow-xl shadow-red-950/50 transition hover:bg-red-700 hover:shadow-red-900/60 focus:outline-none focus:ring-4 focus:ring-red-600/40"
            >
              Iniciar sesión
            </button>
            <p className="mt-3 text-xs md:text-sm text-zinc-400">Acceso seguro con Google o Auth0</p>
          </div>

          <div className="mt-10 flex justify-center gap-2" aria-hidden="true">
            {heroImages.map((image, index) => (
              <span key={image.src} className={`h-1 rounded-full transition-all duration-500 ${index === active ? 'w-10 bg-netflix' : 'w-5 bg-zinc-500/70'}`} />
            ))}
          </div>
        </div>
      </section>

      <section className="relative z-20 -mt-24 pb-20 md:-mt-32">
        <div className="pointer-events-none absolute inset-x-0 top-0 h-40 bg-gradient-to-b from-transparent to-neutral-950" />
        <div className="relative max-w-7xl mx-auto px-6 md:px-10 lg:px-16">
          <div className="mb-5 flex items-end justify-between gap-4">
            <div>
              <h2 className="text-2xl md:text-3xl font-bold text-white">Tendencias en el catálogo</h2>
              <p className="mt-1 text-sm text-zinc-400">Títulos destacados para comenzar a explorar</p>
            </div>
            <div className="flex gap-2">
              <button type="button" aria-label="Ver títulos anteriores" onClick={() => scrollRow(-1)} className="rounded-full border border-zinc-700 bg-black/60 px-4 py-2 text-2xl leading-none text-white transition hover:border-zinc-500 hover:bg-zinc-800">‹</button>
              <button type="button" aria-label="Ver más títulos" onClick={() => scrollRow(1)} className="rounded-full border border-zinc-700 bg-black/60 px-4 py-2 text-2xl leading-none text-white transition hover:border-zinc-500 hover:bg-zinc-800">›</button>
            </div>
          </div>

          <div ref={rowRef} className="no-scrollbar flex gap-4 overflow-x-auto scroll-smooth pb-4 md:gap-6">
            {posters.map(poster => (
              <article key={poster.src} className="w-40 shrink-0 sm:w-48 md:w-56 lg:w-64">
                <div className="aspect-[2/3] overflow-hidden rounded-xl bg-zinc-900 shadow-2xl shadow-black/70 ring-1 ring-white/5 transition-transform duration-300 hover:scale-105">
                  <img src={poster.src} alt={poster.title} loading="lazy" className="h-full w-full object-cover" />
                </div>
                <h3 className="mt-3 truncate text-sm font-semibold text-zinc-200 md:text-base">{poster.title}</h3>
              </article>
            ))}
          </div>
        </div>
      </section>
    </main>
  )
}
