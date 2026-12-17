import { createContext, useContext, useState } from 'react'

const AlertContext = createContext(null)
export function AlertProvider({ children }) {
  const [alert, setAlert] = useState(null)
  const show = (type, message, code) => { setAlert({ type, message, code }); setTimeout(() => setAlert(null), 5000) }
  return <AlertContext.Provider value={{ alert, show, clear: () => setAlert(null) }}>{children}</AlertContext.Provider>
}
export const useAlert = () => useContext(AlertContext)
