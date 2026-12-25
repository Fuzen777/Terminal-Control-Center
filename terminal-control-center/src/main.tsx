import { StrictMode } from "react"
import { createRoot } from "react-dom/client"
import { QueryClient, QueryClientProvider } from "@tanstack/react-query"
import { attachTooltipHost } from "@fuzen/ui/core"
import { App } from "./App"
import { appearanceOptions, getAppInfo, onSystemThemeChanged, queryKeys } from "./api"
import { limitPageMenu } from "./shortcuts"
import { configureTerminals } from "./terminals"
import { applyAppearance, applySystemTheme } from "./theme"
import "./index.css"

const queryClient = new QueryClient()

// Read before the first render: the page's background depends on whether the window has Mica, its colors on the theme
// and accent picked in Settings → Appearance.
const [appInfo, appearance] = await Promise.all([getAppInfo(), appearanceOptions()])
queryClient.setQueryData(queryKeys.appInfo, appInfo)
queryClient.setQueryData(queryKeys.appearance, appearance)
document.documentElement.dataset.backdrop = appInfo.hasMicaBackdrop ? "mica" : "solid"
configureTerminals(appInfo.windowsBuild)
applySystemTheme(appInfo.systemTheme)
applyAppearance(appearance)
void onSystemThemeChanged(applySystemTheme)

limitPageMenu()
// For the shared title bar's buttons, which carry their tooltip in `data-tooltip`. The app's own use `Tooltip`.
attachTooltipHost()

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <App />
    </QueryClientProvider>
  </StrictMode>,
)
