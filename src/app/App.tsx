import { Navigate, Route, Routes, useParams } from 'react-router'

import { AutoPage } from '../features/auto/AutoPage'
import { CleanDialog } from '../features/clean/CleanDialog'
import { Dock } from '../features/clean/Dock'
import { ExplorePage } from '../features/explore/ExplorePage'
import { HistoryPage } from '../features/history/HistoryPage'
import { OverviewPage } from '../features/overview/OverviewPage'
import { ProjectsPage } from '../features/projects/ProjectsPage'
import { SettingsPage } from '../features/settings/SettingsPage'
import { WelcomePage } from '../features/welcome/WelcomePage'
import { TECHS } from '../model/types'
import { useColorMode } from './colorMode'
import { useSession } from './session'
import { Sidebar } from './Sidebar'
import { TopBar } from './TopBar'

function Explore() {
  const { tech } = useParams()
  const known = TECHS.find(one => one === tech)
  return known || tech === 'all' ? <ExplorePage key={tech} tech={known ?? null} /> : <Navigate to="/" replace />
}

/** The window: the menu on the gray frame, the screen set inside. */
export function App() {
  useColorMode()
  const { phase } = useSession()
  if (phase === 'welcome') return <WelcomePage />
  return (
    <div className="flex h-dvh">
      <Sidebar />
      <div className="flex min-w-0 flex-1 flex-col">
        <TopBar />
        <main className="group/main @container/page relative flex min-h-0 flex-1 overflow-hidden rounded-tl-xl border-t border-l border-line bg-page">
          <Routes>
            <Route index element={<OverviewPage />} />
            <Route path="find/:tech" element={<Explore />} />
            <Route path="projects" element={<ProjectsPage />} />
            <Route path="auto" element={<AutoPage />} />
            <Route path="history" element={<HistoryPage />} />
            <Route path="settings" element={<SettingsPage />} />
            <Route path="*" element={<Navigate to="/" replace />} />
          </Routes>
          <Dock />
        </main>
      </div>
      <CleanDialog />
    </div>
  )
}
