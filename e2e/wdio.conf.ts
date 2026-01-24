import type { Options } from '@wdio/types';
import { spawn, ChildProcess } from 'child_process';
import path from 'path';
import { fileURLToPath } from 'url';

// Get __dirname equivalent for ES modules
const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);

// Path to the built Tauri app
const appPath = process.platform === 'win32'
  ? path.join(__dirname, '../src-tauri/target/release/whiskey.exe')
  : path.join(__dirname, '../src-tauri/target/release/whiskey');

let tauriDriver: ChildProcess;

export const config: Options.Testrunner = {
  // WebdriverIO settings
  runner: 'local',
  autoCompileOpts: {
    tsNodeOpts: {
      project: './tsconfig.json',
    },
  },

  // Test specs
  specs: ['./specs/**/*.e2e.ts'],
  exclude: [],

  // Capabilities - using tauri-driver
  capabilities: [
    {
      // tauri-driver uses W3C webdriver protocol
      browserName: 'wry',
      'tauri:options': {
        application: appPath,
      },
    },
  ],

  // Log level
  logLevel: 'info',

  // Base URL (not used for Tauri, but required)
  baseUrl: '',

  // Timeouts
  waitforTimeout: 10000,
  connectionRetryTimeout: 120000,
  connectionRetryCount: 3,

  // Framework
  framework: 'mocha',
  reporters: ['spec'],

  mochaOpts: {
    ui: 'bdd',
    timeout: 60000,
  },

  // Start tauri-driver before tests
  onPrepare: function () {
    return new Promise((resolve, reject) => {
      tauriDriver = spawn('tauri-driver', [], {
        stdio: ['ignore', 'pipe', 'pipe'],
      });

      tauriDriver.stdout?.on('data', (data) => {
        console.log(`tauri-driver: ${data}`);
      });

      tauriDriver.stderr?.on('data', (data) => {
        console.error(`tauri-driver error: ${data}`);
      });

      tauriDriver.on('error', (err) => {
        console.error('Failed to start tauri-driver:', err);
        reject(err);
      });

      // Wait for tauri-driver to be ready
      setTimeout(resolve, 2000);
    });
  },

  // Stop tauri-driver after tests
  onComplete: function () {
    if (tauriDriver) {
      tauriDriver.kill();
    }
  },

  // Port configuration for tauri-driver
  port: 4444,
  path: '/',
};
