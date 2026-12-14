import { spawnSync } from 'node:child_process'

const args = new Set(process.argv.slice(2))
const validFlags = new Set(['--core', '--full', '--vue-only'])

for (const flag of args) {
  if (!validFlags.has(flag)) {
    console.error(`[build-variant] Unknown argument: ${flag}`)
    process.exit(1)
  }
}

const isCore = args.has('--core')
const isFull = args.has('--full')
const vueOnly = args.has('--vue-only')

if (isCore === isFull) {
  console.error('[build-variant] Specify exactly one of --core or --full.')
  process.exit(1)
}

process.env.VITE_ENABLE_BREAK_GUARD = isCore ? 'false' : 'true'
const env = { ...process.env }

function run(command, commandArgs) {
  const result = spawnSync(command, commandArgs, {
    stdio: 'inherit',
    env,
    shell: process.platform === 'win32',
  })

  if (result.error) {
    console.error(`[build-variant] Failed to execute "${command}":`, result.error.message)
    process.exit(1)
  }

  if (result.status !== 0) {
    process.exit(result.status ?? 1)
  }
}

if (vueOnly) {
  run('npx', ['vue-tsc'])
  run('npx', ['vite', 'build'])
} else {
  const tauriArgs = isCore
    ? ['tauri', 'build', '--', '--no-default-features']
    : ['tauri', 'build']
  run('npx', tauriArgs)
}
