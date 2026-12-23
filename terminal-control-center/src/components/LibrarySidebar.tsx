import { useState, type MouseEvent } from "react"
import { Folder, Folders, History, LayoutList, Pencil, PenLine, Play, Plus, Star, Terminal, Trash2 } from "lucide-react"
import type { Entry } from "../bindings/Entry"
import type { ResolvedVirtualFolder } from "../bindings/ResolvedVirtualFolder"
import type { Root } from "../bindings/Root"
import type { RootId } from "../bindings/RootId"
import { entryId, folderTree, placeIsWithin, samePlace, type FolderNode, type Place } from "../places"
import { strings } from "../strings"
import { ContextMenu } from "./ContextMenu"
import { Sidebar, SidebarGroup, SidebarItem } from "./Sidebar"
import { Tooltip } from "./Tooltip"

interface LibrarySidebarProps {
  roots: readonly Root[]
  entries: readonly Entry[]
  virtualFolders: readonly ResolvedVirtualFolder[]
  /** How many entries are running now. */
  runningCount: number
  /** The place the list shows; none while a search or Settings shows instead. */
  current: Place | null
  onSelect: (place: Place) => void
  /** New Command…, on a root (no folders) or a category or project. */
  onNewCommand: (root: RootId, folders: string[]) => void
  onNewVirtualFolder: () => void
  onEditVirtualFolder: (folder: ResolvedVirtualFolder) => void
  onRenameVirtualFolder: (folder: ResolvedVirtualFolder) => void
  onDeleteVirtualFolder: (folder: ResolvedVirtualFolder) => void
  className?: string
}

type SidebarMenu =
  | { kind: "folder"; node: FolderNode; at: { x: number; y: number } }
  | { kind: "virtualFolder"; folder: ResolvedVirtualFolder; at: { x: number; y: number } }

/** The sidebar's places: Library, Virtual Folders, then each root's categories and projects. */
export function LibrarySidebar({
  roots,
  entries,
  virtualFolders,
  runningCount,
  current,
  onSelect,
  onNewCommand,
  onNewVirtualFolder,
  onEditVirtualFolder,
  onRenameVirtualFolder,
  onDeleteVirtualFolder,
  className,
}: LibrarySidebarProps) {
  const tree = folderTree(roots, entries)
  const visibleIds = new Set(entries.map((entry) => entryId(entry.key)))
  const favoriteCount = entries.filter((entry) => entry.favorite).length
  const [menu, setMenu] = useState<SidebarMenu | null>(null)
  const openFolderMenu = (node: FolderNode, event: MouseEvent) => {
    event.preventDefault()
    setMenu({ kind: "folder", node, at: { x: event.clientX, y: event.clientY } })
  }
  const openVirtualFolderMenu = (folder: ResolvedVirtualFolder, event: MouseEvent) => {
    event.preventDefault()
    setMenu({ kind: "virtualFolder", folder, at: { x: event.clientX, y: event.clientY } })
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
      <SidebarGroup
        title={strings.places.virtualFolders}
        action={
          <Tooltip label={strings.virtualFolders.new}>
            <button
              type="button"
              aria-label={strings.virtualFolders.new}
              onClick={onNewVirtualFolder}
              className="inline-flex size-5 shrink-0 items-center justify-center rounded text-fg-muted transition-colors hover:bg-input hover:text-fg focus-visible:outline-2 focus-visible:outline-accent"
            >
              <Plus size={14} />
            </button>
          </Tooltip>
        }
      >
        {virtualFolders.length > 0 &&
          virtualFolders.map((folder) => {
            const count = folder.entries.filter((key) => visibleIds.has(entryId(key))).length
            const place: Place = { kind: "virtualFolder", id: folder.id }
            return (
              <SidebarItem
                key={folder.id}
                label={folder.name}
                icon={Folders}
                count={count}
                current={current !== null && samePlace(current, place)}
                onSelect={() => onSelect(place)}
                onContextMenu={(event) => openVirtualFolderMenu(folder, event)}
              />
            )
          })}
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
              onContextMenu={openFolderMenu}
            />
          ))}
        </SidebarGroup>
      )}
      {menu?.kind === "folder" && (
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
      {menu?.kind === "virtualFolder" && (
        <ContextMenu
          label={menu.folder.name}
          items={[
            {
              label: strings.virtualFolders.edit,
              icon: Pencil,
              onSelect: () => onEditVirtualFolder(menu.folder),
            },
            {
              label: strings.virtualFolders.rename,
              icon: PenLine,
              onSelect: () => onRenameVirtualFolder(menu.folder),
            },
            {
              label: strings.virtualFolders.delete,
              icon: Trash2,
              danger: true,
              onSelect: () => onDeleteVirtualFolder(menu.folder),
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
