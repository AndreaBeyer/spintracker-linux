import { useTranslation } from 'react-i18next'
import clsx from 'clsx'
import { useFilterStore } from '@/stores/filterStore'
import CompactCheckMenu from './CompactCheckMenu'
import { selectedBuyIns, toggleBuyIn } from '@/utils/buyInSelection'

export default function BuyInFilter({ amounts }: { amounts: number[] }) {
  const { t } = useTranslation()
  const buyIn = useFilterStore((state) => state.buyIn)
  const setBuyIn = useFilterStore((state) => state.setBuyIn)
  const selected = selectedBuyIns(buyIn)
  const options = selectedBuyIns([...amounts, ...selected])
  const label = (amount: number) => `${amount}€`
  const summary = selected.length === 1 ? label(selected[0])
    : selected.length > 1 ? t('header.selected_buy_ins', { count: selected.length })
      : options.length === 1 ? label(options[0]) : t('header.choose_buy_ins')

  return (
    <>
      <button type="button" className={clsx('pill', !selected.length && 'active')} aria-pressed={!selected.length}
        onClick={() => setBuyIn('all')}>
        {t('header.all_buy_ins')}
      </button>
      {options.length > 0 && (
        <CompactCheckMenu label={t('header.choose_buy_ins')} summary={summary} active={selected.length > 0}
          title={selected.length ? selected.map(label).join(', ') : undefined}
          options={options.map((amount) => ({
            key: amount, label: label(amount), checked: selected.includes(amount),
            onClick: () => setBuyIn(toggleBuyIn(buyIn, amount)),
          }))} />
      )}
    </>
  )
}
