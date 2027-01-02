import LoadingState from '@/components/ui/LoadingState'
import { lazy, Suspense, useEffect } from 'react'
import { Navigate, Route, Routes, useLocation } from 'react-router-dom'
import Layout from '@/components/layout/Layout'
import ErrorBoundary from '@/components/ui/ErrorBoundary'
import NotificationContainer from '@/components/ui/NotificationContainer'
import BetclicArchiveStatus from '@/components/ui/BetclicArchiveStatus'
import ProgressModal from '@/components/ui/ProgressModal'
import StartupNotice from '@/components/ui/StartupNotice'
import UpdateModal from '@/components/ui/UpdateModal'
import { ipcService } from '@/services/ipcService'
import { useAppStore } from '@/stores/appStore'
import { useAutoImportStore } from '@/stores/autoImportStore'
import { useFilterStore } from '@/stores/filterStore'
import { useUpdateStore } from '@/stores/updateStore'
import { heroNamesOf } from '@/utils/heroNames'
import { canShowHudTab } from '@/utils/hudNavigation'
import { toIsoDay } from '@/utils/exportFilter'

const Dashboard = lazy(() => import('@/views/Dashboard'))
const HandHistory = lazy(() => import('@/views/HandHistory'))
const Analysis = lazy(() => import('@/views/Analysis'))
const Players = lazy(() => import('@/views/Players'))
const LiveHud = lazy(() => import('@/views/LiveHud'))
const Ranges = lazy(() => import('@/views/Ranges'))
const Settings = lazy(() => import('@/views/Settings'))

export default function App() {
  const initialize = useAppStore((s) => s.initialize)
  const refreshAll = useAppStore((s) => s.refreshAll)
  const isInitialized = useAppStore((s) => s.isInitialized)
  const initializeUpdates = useUpdateStore((s) => s.initialize)
  const listenAutoImport = useAutoImportStore((s) => s.listen)
  const { pathname } = useLocation()

  const { heroName, dateRange, customDateFrom, customDateTo, buyIn, simultaneousTables, selectedSession, hasHydrated } = useFilterStore()

  useEffect(() => {
    void initialize()
    return initializeUpdates()
  }, [initialize, initializeUpdates])

  useEffect(() => {
    if (isInitialized) return listenAutoImport()
  }, [isInitialized, listenAutoImport])

  // The HUD finds the hero at a table from the names the user plays under.
  const aliases = useFilterStore((s) => s.aliases)
  useEffect(() => {
    void ipcService.setHudHeroes(heroNamesOf(heroName, aliases))
  }, [heroName, aliases])

  // Any change to the global filters reloads the shared dashboard data.
  useEffect(() => {
    if (hasHydrated && isInitialized) void refreshAll()
  }, [heroName, dateRange, customDateFrom, customDateTo, buyIn, simultaneousTables, selectedSession, hasHydrated, isInitialized, refreshAll])

  // An open window or resumed laptop must not keep yesterday's rolling period.
  useEffect(() => {
    if (!isInitialized || !hasHydrated) return
    let day = toIsoDay(new Date())
    const check = () => {
      const current = toIsoDay(new Date())
      if (current === day) return
      day = current
      void refreshAll()
    }
    const timer = setInterval(check, 30_000)
    window.addEventListener('focus', check)
    document.addEventListener('visibilitychange', check)
    return () => {
      clearInterval(timer)
      window.removeEventListener('focus', check)
      document.removeEventListener('visibilitychange', check)
    }
  }, [isInitialized, hasHydrated, refreshAll])

  return (
    <>
      <Layout>
        <ErrorBoundary resetKey={pathname}>
          {isInitialized ? (
            <Suspense fallback={<LoadingState size="page" />}>
              <Routes>
                <Route path="/" element={<Dashboard />} />
                <Route path="/hands" element={<HandHistory />} />
                <Route path="/analysis" element={<Analysis />} />
                <Route path="/players" element={<Players />} />
                <Route path="/hud" element={canShowHudTab() ? <LiveHud /> : <Navigate to="/" replace />} />
                <Route path="/ranges" element={<Ranges />} />
                <Route path="/settings" element={<Settings />} />
              </Routes>
            </Suspense>
          ) : (
            <StartupNotice />
          )}
        </ErrorBoundary>
      </Layout>
      <NotificationContainer />
      <ProgressModal />
      <BetclicArchiveStatus />
      <UpdateModal />
    </>
  )
}
