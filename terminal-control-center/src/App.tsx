import { useEffect, useState } from "react"
import { FolderSearch } from "lucide-react"
import { showMainWindow } from "./api"
import { AppTitle } from "./components/AppTitle"
import { EmptyState } from "./components/EmptyState"
import { CommandLineField } from "./components/CommandLineField"
import { Sidebar } from "./components/Sidebar"
import { TerminalPanel } from "./components/TerminalPanel"
import { WindowControls } from "./components/WindowControls"
import { DetailsDockContext } from "./detailsDock"
import { usePanelLayout } from "./panelLayout"
import { strings } from "./strings"
import { useRuns } from "./useRuns"

/**
 * The window: the sidebar on the left under the app's name, and the content layer on the right under the rest of the
 * title bar, which holds the window's buttons. The window has no frame of its own (`title_bar.rs`), so the title bar's
 * empty space moves the window and a double-click there maximizes it.
 */
export function App() {
  // Where the details panel goes, along the bottom of the content layer (`DetailsDock`).
  const [detailsDock, setDetailsDock] = useState<HTMLElement | null>(null)
  const runs = useRuns()
  const [panelLayout, setPanelLayout] = usePanelLayout()
  const panelShown = runs.runs.length > 0

  useEffect(() => {
    // After the first frame is painted, so the hidden window never shows blank.
    const frame = requestAnimationFrame(() => void showMainWindow())
    return () => cancelAnimationFrame(frame)
  }, [])

  return (
    <div className="grid h-full grid-cols-[auto_minmax(0,1fr)]">
      <div className="flex h-full min-h-0 w-60 flex-col">
        <div data-tauri-drag-region="deep" className="flex h-14 shrink-0 items-center">
          <div className="min-w-0 flex-1">
            <AppTitle />
          </div>
        </div>
        <Sidebar label={strings.nav.sidebar} className="flex-1" />
      </div>
      <div className="flex min-h-0 flex-col">
        <div data-tauri-drag-region="deep" className="flex h-14 shrink-0 items-center justify-end gap-2">
          <WindowControls />
        </div>
        <main className="flex min-h-0 flex-1 flex-col rounded-tl-lg border-t border-l border-line bg-surface">
          <DetailsDockContext value={detailsDock}>
            <div
              hidden={panelShown && panelLayout.maximized}
              className="relative min-h-0 flex-1 overflow-auto px-6 py-5"
            >
              <EmptyState icon={FolderSearch} title={strings.noRoots.title} body={strings.noRoots.body} />
            </div>
            {import.meta.env.DEV && <CommandLineField onRun={runs.startCommandLine} />}
            {panelShown && (
              <TerminalPanel
                runs={runs.runs}
                activeRun={runs.activeRun}
                onSelect={runs.setActiveRun}
                onStop={runs.stop}
                onRerun={(run) => void runs.rerun(run)}
                onClose={(run) => void runs.close(run)}
                layout={panelLayout}
                onLayoutChange={setPanelLayout}
              />
            )}
          </DetailsDockContext>
          <div ref={setDetailsDock} />
        </main>
      </div>
    </div>
  )
}
