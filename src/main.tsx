import './app/theme.css'

import { Tooltip } from '@base-ui/react/tooltip'
import { isTauri } from '@tauri-apps/api/core'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { HashRouter } from 'react-router'

import { App } from './app/App'
import { SessionProvider } from './app/SessionProvider'
import { UpdateProvider } from './app/UpdateProvider'
import { CoreContext } from './core/core'
import { macCore } from './core/macCore'
import { fakeCore } from './fake/fakeCore'
import { I18nProvider } from './i18n/I18nProvider'
import { restoreSide } from './shared/side'

const root = document.getElementById('root')
if (!root) throw new Error('#root is missing from index.html')

// In a browser the interface runs on fake data; in its window, on the real Mac.
const core = import.meta.env.DEV && !isTauri() ? fakeCore : macCore
const start = localStorage.getItem('terabye-seen') || (await core.readsAll()) ? 'scanning' : 'welcome'

restoreSide()

createRoot(root).render(
  <StrictMode>
    <I18nProvider>
      <CoreContext value={core}>
        <SessionProvider start={start}>
          <UpdateProvider>
            <Tooltip.Provider delay={350}>
              <HashRouter>
                <App />
              </HashRouter>
            </Tooltip.Provider>
          </UpdateProvider>
        </SessionProvider>
      </CoreContext>
    </I18nProvider>
  </StrictMode>,
)
