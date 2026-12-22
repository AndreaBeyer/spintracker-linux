import { useEffect, useId, useRef, useState } from 'react'
import { ChevronDown, Check } from 'lucide-react'
import clsx from 'clsx'

interface Option {
  key: string | number
  label: string
  checked: boolean
  checkable?: boolean
  onClick: () => void
}

interface Props {
  label: string
  summary: string
  active: boolean
  title?: string
  options: Option[]
}

/** A compact menu of independently selectable filters. */
export default function CompactCheckMenu({ label, summary, active, title, options }: Props) {
  const [open, setOpen] = useState(false)
  const menuId = useId()
  const trigger = useRef<HTMLButtonElement>(null)
  const menu = useRef<HTMLDivElement>(null)
  const root = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) return
    const onOutside = (event: PointerEvent) => {
      if (event.target instanceof Node && !root.current?.contains(event.target)) setOpen(false)
    }
    document.addEventListener('pointerdown', onOutside, true)
    return () => document.removeEventListener('pointerdown', onOutside, true)
  }, [open])

  function close() {
    setOpen(false)
    trigger.current?.focus()
  }

  return (
    <div ref={root} className="relative" onKeyDown={(event) => {
      if (open && event.key === 'Escape') { event.preventDefault(); close() }
    }}>
      <button ref={trigger} type="button" className={clsx('pill', active && 'active')}
        aria-label={`${label}: ${summary}`} aria-expanded={open} aria-controls={open ? menuId : undefined}
        title={title}
        onKeyDown={(event) => {
          if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
            event.preventDefault()
            setOpen(true)
            menu.current?.querySelector('button')?.focus()
          }
        }}
        onClick={() => setOpen((value) => !value)}>
        {summary} <ChevronDown className="w-3.5 h-3.5" />
      </button>
      {open && (
        <>
          <div ref={menu} id={menuId} role="group" aria-label={label}
            className="absolute left-0 top-full mt-1.5 z-50 w-max min-w-[7rem] rounded-[10px] border border-dark-200 bg-dark-300 shadow-xl"
            onKeyDown={(event) => {
              const buttons = Array.from(menu.current?.querySelectorAll('button') ?? [])
              const current = buttons.indexOf(document.activeElement as HTMLButtonElement)
              const target = event.key === 'ArrowDown' ? Math.min(current + 1, buttons.length - 1)
                : event.key === 'ArrowUp' ? Math.max(current - 1, 0)
                  : event.key === 'Home' ? 0 : event.key === 'End' ? buttons.length - 1 : null
              if (target !== null) { event.preventDefault(); buttons[target]?.focus() }
            }}>
            <div className="max-h-72 overflow-y-auto p-1">
              {options.map((option, index) => (
                <button key={option.key} type="button" aria-pressed={option.checked} autoFocus={index === 0}
                  className={clsx('flex w-full items-center justify-between gap-3 whitespace-nowrap rounded-md px-2.5 py-2 text-sm hover:bg-dark-400',
                    option.checked ? 'bg-primary-500/10 text-primary-400' : 'text-gray-300')}
                  onClick={option.onClick}>
                  <span>{option.label}</span>
                  {option.checkable !== false && (
                    <span className={clsx('flex h-4 w-4 shrink-0 items-center justify-center rounded border', option.checked ? 'border-primary-500 bg-primary-500 text-onprimary' : 'border-dark-100')}>
                      {option.checked && <Check className="h-3 w-3" />}
                    </span>
                  )}
                </button>
              ))}
            </div>
          </div>
        </>
      )}
    </div>
  )
}
