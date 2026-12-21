import { useEffect, useState } from 'react'
import { createPortal } from 'react-dom'
import { useTranslation } from 'react-i18next'
import { ipcService } from '@/services/ipcService'
import { logError } from '@/utils/log'
import { DELETE_ROOMS, type DeleteRoom, type HandDeletionPlan } from '@/utils/handDeletion'

const ROOM_NAMES: Record<DeleteRoom, string> = { betclic: 'Betclic', unibet: 'Unibet', winamax: 'Winamax' }
const key = 'settings.database.delete_filtered'

export default function ScopedDeleteDialog({ onClose, onDeleted }: {
  onClose: () => void
  onDeleted: (hands: number) => void
}) {
  const { t, i18n } = useTranslation()
  const [room, setRoom] = useState<DeleteRoom | ''>('')
  const [buyIn, setBuyIn] = useState('')
  const [dateFrom, setDateFrom] = useState('')
  const [dateTo, setDateTo] = useState('')
  const [buyIns, setBuyIns] = useState<number[] | null>(null)
  const [plan, setPlan] = useState<HandDeletionPlan | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState('')
  const valid = Boolean(room || buyIn !== '' || dateFrom || dateTo) && !(dateFrom && dateTo && dateFrom > dateTo)
  const currency = new Intl.NumberFormat(i18n.language, { style: 'currency', currency: 'EUR' })
  const number = new Intl.NumberFormat(i18n.language)

  useEffect(() => {
    let cancelled = false
    void ipcService.deletionBuyIns().then((result) => {
      if (cancelled) return
      if (result.success && result.data) setBuyIns(result.data)
      else {
        logError('Filtered deletion: failed to load buy-ins', result.error ?? result.message)
        setError(t(`${key}.error`))
      }
    })
    return () => { cancelled = true }
  }, [t])

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !busy) onClose()
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [busy, onClose])

  const preview = async () => {
    if (!valid || busy) return
    setBusy(true)
    setError('')
    try {
      const result = await ipcService.previewHandDeletion({
        room: room || null,
        buyInCents: buyIn === '' ? null : Number(buyIn),
        dateFrom: dateFrom || null,
        dateTo: dateTo || null,
      })
      if (result.success && result.data) {
        if (result.data.hands > 0) setPlan(result.data)
        else setError(t(`${key}.empty`))
      } else {
        logError('Filtered deletion: preview failed', result.error ?? result.message)
        setError(t(`${key}.error`))
      }
    } finally {
      setBusy(false)
    }
  }

  const remove = async () => {
    if (!plan || busy) return
    setBusy(true)
    setError('')
    try {
      const result = await ipcService.applyHandDeletion(plan)
      if (result.success && result.data !== undefined) {
        onDeleted(result.data)
      } else {
        setPlan(null)
        if (!result.stale) logError('Filtered deletion: deletion failed', result.error ?? result.message)
        setError(t(`${key}.${result.stale ? 'stale' : 'error'}`))
      }
    } finally {
      setBusy(false)
    }
  }

  return createPortal(
    <div className="fixed inset-0 z-[90] flex items-center justify-center bg-black/60 p-4" onClick={() => !busy && onClose()}>
      <div role={plan ? 'alertdialog' : 'dialog'} aria-modal="true" aria-labelledby="scoped-delete-title"
        className="w-full max-w-[500px] rounded-lg border border-dark-200 bg-dark-300 p-6 shadow-xl"
        onClick={(event) => event.stopPropagation()}>
        <h3 id="scoped-delete-title" className="mb-2 text-lg font-semibold text-gray-100">{t(`${key}.title`)}</h3>
        <p className="mb-4 text-sm text-gray-400">{t(`${key}.intro`)}</p>
        <fieldset disabled={busy || plan !== null} className="grid grid-cols-2 gap-3 text-sm text-gray-300">
          <label className="space-y-1">
            <span>{t(`${key}.room`)}</span>
            <select autoFocus className="select w-full" value={room} onChange={(e) => setRoom(e.target.value as DeleteRoom | '')}>
              <option value="">{t(`${key}.all_rooms`)}</option>
              {DELETE_ROOMS.map((name) => <option key={name} value={name}>{ROOM_NAMES[name]}</option>)}
            </select>
          </label>
          <label className="space-y-1">
            <span>{t(`${key}.buy_in`)}</span>
            <select className="select w-full" value={buyIn} disabled={buyIns === null} onChange={(e) => setBuyIn(e.target.value)}>
              <option value="">{t(`${key}.all_buy_ins`)}</option>
              {buyIns?.map((cents) => <option key={cents} value={cents}>{currency.format(cents / 100)}</option>)}
            </select>
          </label>
          <label className="space-y-1">
            <span>{t(`${key}.date_from`)}</span>
            <input className="select w-full" type="date" value={dateFrom} max={dateTo || undefined} onChange={(e) => setDateFrom(e.target.value)} />
          </label>
          <label className="space-y-1">
            <span>{t(`${key}.date_to`)}</span>
            <input className="select w-full" type="date" value={dateTo} min={dateFrom || undefined} onChange={(e) => setDateTo(e.target.value)} />
          </label>
        </fieldset>
        {plan && <p className="mt-4 text-sm text-gray-100" role="status">{t(`${key}.confirmation`, { hands: number.format(plan.hands) })}</p>}
        {error && <p className="mt-4 text-sm text-profit-negative" role="alert">{error}</p>}
        <div className="mt-5 flex flex-wrap justify-end gap-3">
          <button className="btn-secondary" disabled={busy} onClick={onClose}>{t('common.cancel')}</button>
          {plan ? (
            <button className="btn-danger" disabled={busy} onClick={() => void remove()}>{t(`${key}.confirm`)}</button>
          ) : (
            <button className="btn-secondary" disabled={busy || !valid} onClick={() => void preview()}>{t(`${key}.preview`)}</button>
          )}
        </div>
      </div>
    </div>,
    document.body,
  )
}
