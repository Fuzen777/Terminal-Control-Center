import { useCallback, useEffect, useState } from "react"
import { useQuery, useQueryClient } from "@tanstack/react-query"
import { addRoot, listEntries, listRoots, onIndexChanged, pickFolder, queryKeys } from "./api"
import { describeRootError, type ErrorDescription } from "./errors"
import { strings } from "./strings"

/** The roots, as Settings and the sidebar show them. */
export function useRoots() {
  return useQuery({ queryKey: queryKeys.roots, queryFn: listRoots })
}

/** Every entry and the roots being scanned, read again whenever the app says the index changed. */
export function useEntries() {
  const queryClient = useQueryClient()
  useEffect(() => {
    const listening = onIndexChanged(() => void queryClient.invalidateQueries({ queryKey: queryKeys.entries }))
    return () => void listening.then((unlisten) => unlisten())
  }, [queryClient])
  return useQuery({ queryKey: queryKeys.entries, queryFn: listEntries })
}

/** Add Folder…: asks for a folder, then adds it as a root. Says why when it can't be added. */
export function useAddFolder() {
  const queryClient = useQueryClient()
  const [adding, setAdding] = useState(false)
  const [error, setError] = useState<ErrorDescription | null>(null)
  const addFolder = useCallback(async () => {
    const path = await pickFolder(strings.roots.pickFolder)
    if (path === null) return
    setAdding(true)
    setError(null)
    try {
      await addRoot(path)
      await queryClient.invalidateQueries({ queryKey: queryKeys.roots })
    } catch (failure) {
      setError(describeRootError(failure))
    } finally {
      setAdding(false)
    }
  }, [queryClient])
  return { addFolder, adding, error }
}
