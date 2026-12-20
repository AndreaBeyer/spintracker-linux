import { withoutRoomIds } from '@/utils/playerName'

export function formatActionTimeline(actions: Array<{ street?: unknown; description?: unknown }>): string {
  return actions.flatMap(({ street, description }) => {
    if (typeof description !== 'string' || description.trim().length === 0) return []
    const prefix = typeof street === 'string' && street ? `${street} · ` : ''
    return [prefix + withoutRoomIds(description)]
  }).join('\n')
}

export async function copyActionText(text: string): Promise<boolean> {
  const copySelection = () => {
    const previous = document.activeElement
    const field = document.createElement('textarea')
    field.value = text
    field.readOnly = true
    field.style.cssText = 'position:fixed;left:0;top:0;width:1px;height:1px;opacity:0'
    document.body.appendChild(field)
    try {
      field.focus({ preventScroll: true })
      field.select()
      return document.execCommand('copy')
    } catch {
      return false
    } finally {
      field.remove()
      if (previous instanceof HTMLElement) previous.focus({ preventScroll: true })
    }
  }

  // Preserve the click's user gesture, including in WebKitGTK embedded views.
  if (copySelection()) return true
  try {
    await navigator.clipboard.writeText(text)
    return true
  } catch {
    return false
  }
}
