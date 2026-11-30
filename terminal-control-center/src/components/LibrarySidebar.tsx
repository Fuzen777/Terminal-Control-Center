import { useState, type MouseEvent } from "react"
import { Folder, History, LayoutList, Play, Star, Terminal } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import type { Root } from "../bindings/Root"
import type { RootId } from "../bindings/RootId"
import { folderTree, placeIsWithin, samePlace, type FolderNode, type Place } from "../places"
import { strings } from "../strings"
import { ContextMenu } from "./ContextMenu"
import { Sidebar, SidebarGroup, SidebarItem } from "./Sidebar"

interface LibrarySidebarProps {
  roots: readonly Root[]
  entries: readonly Entry[]
  /** How many entries are running now. */
  runningCount: number
  /** The place the list shows; none while a search or Settings shows instead. */
  current: Place | null
  onSelect: (place: Place) => void
  /** New Command…, on a root (no folders) or a category or project. */
  onNewCommand: (root: RootId, folders: string[]) => void
  className?: string
}

/** The sidebar's places: everything, Favorites, Running and Recent, then each root's categories and projects. */
export function LibrarySidebar({
  roots,
  entries,
  runningCount,
  current,
  onSelect,
  onNewCommand,
  className,
}: LibrarySidebarProps) {
  const tree = folderTree(roots, entries)
  const favoriteCount = entries.filter((entry) => entry.favorite).length
  const [menu, setMenu] = useState<{ node: FolderNode; at: { x: number; y: number } } | null>(null)
  const openMenu = (node: FolderNode, event: MouseEvent) => {
    event.preventDefault()
    setMenu({ node, at: { x: event.clientX, y: event.clientY } })
  }
  const item = (place: Place, label: string, icon: typeof Star, count?: number) => (
    <SidebarItem
      label={label}
      icon={icon}
      count={count}
      current={current !== null && samePlace(current, place)}
      onSelect={() => onSelect(place)}
    />
  )
  return (
    <Sidebar label={strings.nav.sidebar} className={className}>
      <SidebarGroup title={strings.places.library}>
        {item({ kind: "all" }, strings.places.all, LayoutList, entries.length)}
        {item({ kind: "favorites" }, strings.places.favorites, Star, favoriteCount > 0 ? favoriteCount : undefined)}
        {item({ kind: "running" }, strings.places.running, Play, runningCount > 0 ? runningCount : undefined)}
        {item({ kind: "recent" }, strings.places.recent, History)}
      </SidebarGroup>
      {tree.length > 0 && (
        <SidebarGroup title={strings.places.folders}>
          {tree.map((node) => (
            <FolderItems
              key={node.root}
              node={node}
              depth={0}
              current={current}
              onSelect={onSelect}
              onContextMenu={openMenu}
            />
          ))}
        </SidebarGroup>
      )}
      {menu && (
        <ContextMenu
          label={menu.node.label}
          items={[
            {
              label: strings.commands.new,
              icon: Terminal,
              onSelect: () => onNewCommand(menu.node.root, menu.node.folders),
            },
          ]}
          at={menu.at}
          onClose={() => setMenu(null)}
        />
      )}
    </Sidebar>
  )
}

interface FolderItemsProps {
  node: FolderNode
  depth: number
  current: Place | null
  onSelect: (place: Place) => void
  onContextMenu: (node: FolderNode, event: MouseEvent) => void
}

/** A root, category or project, and under it its children when it's a root or holds the current place. */
function FolderItems({ node, depth, current, onSelect, onContextMenu }: FolderItemsProps) {
  const place: Place = { kind: "folder", root: node.root, folders: node.folders }
  const open = depth === 0 || (current !== null && placeIsWithin(current, node))
  return (
    <>
      <SidebarItem
        label={node.label}
        icon={depth === 0 ? Folder : undefined}
        count={node.count}
        depth={depth}
        current={current !== null && samePlace(current, place)}
        onSelect={() => onSelect(place)}
        onContextMenu={(event) => onContextMenu(node, event)}
      />
      {open &&
        node.children.map((child) => (
          <FolderItems
            key={child.label}
            node={child}
            depth={depth + 1}
            current={current}
            onSelect={onSelect}
            onContextMenu={onContextMenu}
          />
        ))}
    </>
  )
}
