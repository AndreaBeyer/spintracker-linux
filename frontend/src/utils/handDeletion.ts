export const DELETE_ROOMS = ['betclic', 'unibet', 'winamax'] as const
export type DeleteRoom = typeof DELETE_ROOMS[number]

export interface HandDeletionFilter {
  room: DeleteRoom | null
  buyInCents: number | null
  dateFrom: string | null
  dateTo: string | null
}

export interface HandDeletionPlan {
  filter: HandDeletionFilter
  databaseId: string
  version: number
  hands: number
}
