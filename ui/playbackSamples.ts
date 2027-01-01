// Loaded only at the first playback. Inlined data URLs, not network fetches:
// the Tauri CSP does not allow arbitrary connect-src requests.
// Credits and licenses: audio/NOTICE.txt (also displayed in About).
import voiceC3 from './audio/voice-c3.wav?inline'
import voiceC4 from './audio/voice-c4.wav?inline'

// Same singer, two recorded registers. Measured roots relative to C4.
export type Sample = { root: number; buffer: AudioBuffer }
const recordings = [
  { root: -11.804, url: voiceC3 },
  { root: 0.104, url: voiceC4 },
]
export const loopStart = 0.4

function bytes(url: string) {
  const separator = url.indexOf(',')
  if (separator < 0 || !url.slice(0, separator).endsWith(';base64'))
    throw new Error('Expected a bundled audio data URL')
  const binary = atob(url.slice(separator + 1))
  return Uint8Array.from(binary, char => char.charCodeAt(0)).buffer
}

export async function loadSamples(audio: AudioContext): Promise<Sample[]> {
  const results = await Promise.allSettled(recordings.map(async ({ root, url }) => {
    const buffer = await audio.decodeAudioData(bytes(url))
    if (buffer.duration <= loopStart) throw new Error('Audio sample too short')
    return { root, buffer }
  }))
  return results.flatMap(result => result.status === 'fulfilled' ? [result.value] : [])
}
