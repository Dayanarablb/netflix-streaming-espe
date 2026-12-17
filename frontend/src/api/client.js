const BASE = import.meta.env.VITE_API_BASE_URL || 'http://localhost:8080'

export async function apiFetch(path, options = {}, token) {
  const res = await fetch(`${BASE}${path}`, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(token ? { Authorization: `Bearer ${token}` } : {}),
      ...(options.headers || {})
    }
  })

  const text = await res.text()
  let data = null
  try { data = text ? JSON.parse(text) : null } catch { data = text }

  if (!res.ok) {
    const msg = data?.error?.message || data?.message || `HTTP ${res.status}`
    const err = new Error(msg)
    err.status = res.status
    err.code = data?.error?.code || `HTTP_${res.status}`
    err.payload = data
    throw err
  }
  return data
}
