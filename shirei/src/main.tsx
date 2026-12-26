import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { attachTooltipHost, registerChangelogIcons } from "@fuzen/ui/core"
import { ToastOverlay } from "@fuzen/ui/tauri/react"
import changelogIcons from "virtual:fuzen-changelog-icons"
import { App } from "./App"
import { NotificationProvider } from "./components/NotificationProvider"
import {
  appearanceOptions,
  getAppInfo,
  notificationOptions,
  onAppearanceChanged,
  onSystemThemeChanged,
  queryKeys,
} from "./api"
import { prefersReducedMotion } from "./motion"
import { limitPageMenu } from "./shortcuts"
import { configureTerminals } from "./terminals"
import { applyAppearance, applySystemTheme } from "./theme"
import "./index.css"

const isToastOverlay = new URLSearchParams(window.location.search).get("window") === "fuzen-toasts"

if (isToastOverlay) {
  document.documentElement.dataset.window = "fuzen-toasts"
  const [appInfo, appearance] = await Promise.all([getAppInfo(), appearanceOptions()])
  applySystemTheme(appInfo.systemTheme)
  applyAppearance(appearance, appInfo)
  void onSystemThemeChanged(applySystemTheme)
  void onAppearanceChanged((next) => applyAppearance(next, appInfo))
  attachTooltipHost()

  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <ToastOverlay reducedMotion={prefersReducedMotion()} manageTooltips={false} />
    </StrictMode>,
  )
} else {
  const queryClient = new QueryClient()
  registerChangelogIcons(changelogIcons)

  // Read before the first render: the page's colors, backdrop and notification preferences depend on saved settings.
  const [appInfo, appearance, notifications] = await Promise.all([
    getAppInfo(),
    appearanceOptions(),
    notificationOptions(),
  ])
  queryClient.setQueryData(queryKeys.appInfo, appInfo)
  queryClient.setQueryData(queryKeys.appearance, appearance)
  queryClient.setQueryData(queryKeys.notifications, notifications)
  configureTerminals(appInfo.windowsBuild)
  applySystemTheme(appInfo.systemTheme)
  applyAppearance(appearance, appInfo)
  void onSystemThemeChanged(applySystemTheme)

  limitPageMenu()
  // For the shared title bar's buttons, which carry their tooltip in `data-tooltip`. The app's own use `Tooltip`.
  attachTooltipHost()

  createRoot(document.getElementById("root")!).render(
    <StrictMode>
      <QueryClientProvider client={queryClient}>
        <NotificationProvider>
          <App />
        </NotificationProvider>
      </QueryClientProvider>
    </StrictMode>,
  )
}
