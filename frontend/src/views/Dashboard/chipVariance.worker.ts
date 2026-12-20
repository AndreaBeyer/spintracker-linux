import { chipVariance, type ChipSample } from '@/utils/varianceSimulator'

self.onmessage = ({ data }: MessageEvent<ChipSample>) => {
  self.postMessage(chipVariance(data))
}
