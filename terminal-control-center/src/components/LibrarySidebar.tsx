import { Folder, History, LayoutList, Play, Star } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import type { Root } from "../bindings/Root"
import { folderTree, placeIsWithin, samePlace, type FolderNode, type Place } from "../places"
import { strings } from "../strings"
import { Sidebar, SidebarGroup, SidebarItem } from "./Sidebar"

interface LibrarySidebarProps {
  roots: readonly Root[]
  entries: readonly Entry[]
  /** How many entries are running now. */
  runningCount: number
  /** The place the list shows; none while a search or Settings shows instead. */
  current: Place | null
  onSelect: (place: Place) => void
  className?: string
}

/** The sidebar's places: everything, Favorites, Running and Recent, then each root's categories and projects. */
export function LibrarySidebar({ roots, entries, runningCount, current, onSelect, className }: LibrarySidebarProps) {
  const tree = folderTree(roots, entries)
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
        {item({ kind: "favorites" }, strings.places.favorites, Star)}
        {item({ kind: "running" }, strings.places.running, Play, runningCount > 0 ? runningCount : undefined)}
        {item({ kind: "recent" }, strings.places.recent, History)}
      </SidebarGroup>
      {tree.length > 0 && (
        <SidebarGroup title={strings.places.folders}>
          {tree.map((node) => (
            <FolderItems key={node.root} node={node} depth={0} current={current} onSelect={onSelect} />
          ))}
        </SidebarGroup>
      )}
    </Sidebar>
  )
}

interface FolderItemsProps {
  node: FolderNode
  depth: number
  current: Place | null
  onSelect: (place: Place) => void
}

/** A root, category or project, and under it its children when it's a root or holds the current place. */
function FolderItems({ node, depth, current, onSelect }: FolderItemsProps) {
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
      />
      {open &&
        node.children.map((child) => (
          <FolderItems key={child.label} node={child} depth={depth + 1} current={current} onSelect={onSelect} />
        ))}
    </>
  )
}
