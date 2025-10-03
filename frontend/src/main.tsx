import { createRoot } from 'react-dom/client'
import './index.css'
import App from './App.tsx'

createRoot(document.getElementById('root')!).render(
  // Temporarily disable StrictMode to avoid double WebSocket connections
  // <StrictMode>
    <App />
  // </StrictMode>,
)
