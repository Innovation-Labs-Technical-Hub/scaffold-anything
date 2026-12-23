// Which part may import which. The reasons are in .principles/typescript.md.
//
// The rules see where an import really ends, after package names and exports
// are resolved, so a longer way around leads to the same answer.

const MODULE = '^services/([^/]+)/modules/([^/]+)/';
const TESTS = '[.]test[.]tsx?$';
const DATABASE_PACKAGES = '(^|/)node_modules/(drizzle-orm|drizzle-kit|pg|better-auth(?!/dist/client/))(/|$)';
// Where an app keeps something, or signs somebody in.
const KEEPERS =
  '(^|/)node_modules/(@?better-auth|expo-(secure-store|file-system|sqlite)|@react-native-async-storage|react-native-mmkv)/';

// Pictures, sounds and fonts of an app. They know nobody.
const ASSETS = 'assets/.+[.](gif|jpe?g|mp3|mp4|otf|png|svg|ttf|webp)$';

/** @type {import('dependency-cruiser').IConfiguration} */
module.exports = {
  forbidden: [
    {
      name: 'no-cycles',
      comment: 'Two files that need each other are one file, or a third one is missing.',
      severity: 'error',
      from: {},
      // What a tool writes may name the types of the file that uses it.
      to: { circular: true, viaOnly: { pathNot: '[.]gen[.]ts$' } },
    },
    {
      name: 'only-what-exists',
      comment: 'The import leads nowhere, or to a package its own package.json does not name.',
      severity: 'error',
      from: {},
      to: { couldNotResolve: true },
    },
    {
      name: 'module-public-entry',
      comment: 'A module is used through its src/index.ts. Anything else in it may change on any day.',
      severity: 'error',
      from: { path: MODULE },
      to: {
        path: '^services/[^/]+/modules/',
        pathNot: ['^services/$1/modules/$2/', '^services/$1/modules/[^/]+/src/index[.]ts$'],
      },
    },
    {
      name: 'module-wiring-by-the-service',
      comment: 'Only the service itself puts modules together and lists their tables.',
      severity: 'error',
      from: { pathNot: ['^services/[^/]+/src/', '^services/[^/]+/modules/'] },
      to: { path: '^services/[^/]+/modules/' },
    },
    {
      name: 'service-uses-module-exports',
      comment: 'The service uses the exports of a module, not the files behind them.',
      severity: 'error',
      from: { path: '^services/([^/]+)/src/' },
      to: {
        path: '^services/[^/]+/modules/',
        pathNot: '^services/$1/modules/[^/]+/src/(index|module|tables)[.]ts$',
      },
    },
    {
      name: 'domain-stands-alone',
      comment: 'Domain rules do not know the database, HTTP or the use cases.',
      severity: 'error',
      from: { path: `${MODULE}src/domain/`, pathNot: TESTS },
      to: { pathNot: ['^services/$1/modules/$2/src/domain/', '^libs/core/ts/kernel/'] },
    },
    {
      name: 'application-knows-no-adapter',
      comment: 'A use case names what it needs as a port. The adapter comes from outside.',
      severity: 'error',
      from: { path: `${MODULE}src/application/`, pathNot: TESTS },
      to: {
        pathNot: [
          '^services/$1/modules/$2/src/(domain|application)/',
          '^services/$1/modules/(?!$2/)[^/]+/src/index[.]ts$',
          '^libs/core/ts/kernel/',
        ],
      },
    },
    {
      name: 'module-imports-from-a-short-list',
      comment:
        'A module uses the kernel, the database door, its contract, other modules and the HTTP library.',
      severity: 'error',
      from: { path: MODULE, pathNot: TESTS },
      to: {
        pathNot: [
          '^services/$1/modules/',
          '^services/$1/contract/',
          '^libs/core/ts/kernel/',
          '^libs/core/ts/database/src/index[.]ts$',
          '(^|/)node_modules/@hono/zod-openapi/',
          // Others of its files read the settings or open connections.
          '(^|/)node_modules/hono/dist/(types/)?(index|http-exception)[.]',
        ],
      },
    },
    {
      name: 'database-only-through-the-door',
      comment:
        'Modules and apps never hold a raw connection. The database library decides which rows they see.',
      severity: 'error',
      from: { path: [`${MODULE}`, '^apps/'] },
      to: { path: [DATABASE_PACKAGES, '^libs/core/ts/database/src/(?!index[.]ts|testing[.]ts)'] },
    },
    {
      name: 'module-imports-are-static',
      comment: 'An import inside code can name its target at run time, where no check sees it.',
      severity: 'error',
      from: { path: MODULE },
      to: { dynamic: true },
    },
    {
      name: 'contract-stands-alone',
      comment: 'A contract says what goes over the network. What it hands on, every module and app can use.',
      severity: 'error',
      from: { path: '^services/([^/]+)/contract/', pathNot: TESTS },
      to: { pathNot: ['^services/$1/contract/', '(^|/)node_modules/zod/'] },
    },
    {
      name: 'kernel-stands-alone',
      comment: 'Every domain may use the kernel, so it hands on nothing they may not use.',
      severity: 'error',
      from: { path: '^libs/core/ts/kernel/', pathNot: TESTS },
      to: { pathNot: '^libs/core/ts/kernel/' },
    },
    {
      name: 'code-in-its-place',
      comment: 'Code that runs is in apps/, services/ or libs/, where these rules know what it is.',
      severity: 'error',
      from: { path: '^(apps|services|libs)/' },
      to: { path: ['^[.]', '^(?!(apps|services|libs|node_modules)/)[^/]+/.+[.][a-z]+$', '^[^/]+[.][a-z]+$'] },
    },
    {
      name: 'apps-use-contracts',
      comment: 'An app knows a service by its contract only, and never reaches the database.',
      severity: 'error',
      from: { path: '^apps/' },
      to: { path: ['^services/(?![^/]+/contract/)', '^libs/core/ts/database/'] },
    },
    {
      name: 'apps-stay-apart',
      comment: 'An app that needs a file of another one cannot change alone. Share it as a library.',
      severity: 'error',
      from: { path: '^apps/([^/]+)/' },
      to: { path: '^apps/', pathNot: '^apps/$1/' },
    },
    {
      name: 'features-stay-apart',
      comment: 'Features of an app meet in its pages. A feature uses itself, and what all of them share.',
      severity: 'error',
      from: { path: '^apps/([^/]+)/src/features/([^/]+)/' },
      to: {
        path: '^apps/',
        pathNot: [
          '^apps/$1/src/features/$2/',
          '^apps/$1/src/((components|lib)/|testing[.]ts$)',
          `^apps/$1/${ASSETS}`,
        ],
      },
    },
    {
      name: 'feature-public-entry',
      comment: 'A page uses a feature through its index.ts. Anything else in it may change on any day.',
      severity: 'error',
      from: { path: '^apps/([^/]+)/', pathNot: '^apps/[^/]+/src/(features/|composition([.]test)?[.]ts$)' },
      to: { path: '^apps/$1/src/features/[^/]+/', pathNot: '^apps/$1/src/features/[^/]+/index[.]ts$' },
    },
    {
      name: 'app-domain-stands-alone',
      comment: 'What a feature decides by itself knows no screen, no storage and no network.',
      severity: 'error',
      from: { path: '^apps/([^/]+)/src/features/([^/]+)/domain/', pathNot: TESTS },
      to: { pathNot: ['^apps/$1/src/features/$2/domain/', '^services/[^/]+/contract/'] },
    },
    {
      name: 'app-application-knows-no-adapter',
      comment:
        'A use case of an app names what it needs as a port. The adapter comes from src/composition.ts.',
      severity: 'error',
      from: { path: '^apps/([^/]+)/src/features/([^/]+)/application/', pathNot: TESTS },
      to: {
        pathNot: [
          '^apps/$1/src/features/$2/(domain|application)/',
          '^services/[^/]+/contract/',
          '(^|/)node_modules/@tanstack/(react-query|query-core)/',
        ],
      },
    },
    {
      name: 'adapters-only-in-the-composition',
      comment: 'Only src/composition.ts knows what stands behind a port, so that it can be replaced there.',
      severity: 'error',
      from: {
        path: '^apps/',
        pathNot: '^apps/[^/]+/src/(composition([.]test)?[.]ts$|platform/|features/[^/]+/adapters/)',
      },
      to: { path: '^apps/[^/]+/src/(platform|features/[^/]+/adapters)/' },
    },
    {
      name: 'session-behind-a-port',
      comment: 'What keeps the session of a user is in one place, where a review finds it.',
      severity: 'error',
      from: {
        path: '^apps/[^/]+/src/',
        pathNot: ['^apps/[^/]+/src/(platform|features/[^/]+/adapters)/', TESTS],
      },
      to: { path: KEEPERS },
    },
    {
      name: 'shared-code-knows-no-feature',
      comment: 'What several features share cannot depend on one of them, or on a page.',
      severity: 'error',
      from: { path: '^apps/([^/]+)/src/(components|lib|platform)/' },
      to: { path: '^apps/', pathNot: [`^apps/$1/${ASSETS}`, '^apps/$1/src/(components|lib|platform)/'] },
    },
    {
      name: 'services-stay-apart',
      comment: 'A service knows another one by its contract only.',
      severity: 'error',
      from: { path: '^services/([^/]+)/' },
      to: { path: '^services/', pathNot: ['^services/$1/', '^services/[^/]+/contract/'] },
    },
    {
      name: 'libraries-know-no-user',
      comment: 'A library that imports an app or a service cannot be used by another one.',
      severity: 'error',
      from: { path: '^libs/' },
      to: { path: '^(apps|services)/' },
    },
    {
      name: 'tests-stay-out',
      comment: 'Code that runs does not import a test or what is made for tests.',
      severity: 'error',
      from: {
        pathNot: [TESTS, '/src/testing[.]ts$', '/(tests|e2e)/', '[.]config[.]ts$', '[.]stories[.]tsx$'],
      },
      to: { path: [TESTS, '/src/testing[.]ts$', '/(tests|e2e)/'] },
    },
  ],
  options: {
    exclude: {
      // What an app or a service is built into. The same names inside a package
      // are not left out: an import is judged only when its file is seen.
      path: ['^(apps|services)/[^/]+/(dist|[.]output|[.]turbo|[.]wrangler)/'],
    },
    // An import of these is seen and judged. What they import is not.
    doNotFollow: { path: ['node_modules', '^tools/', '^[.]'] },
    tsPreCompilationDeps: true,
    detectJSDocImports: true,
    combinedDependencies: false,
    enhancedResolveOptions: {
      exportsFields: ['exports'],
      conditionNames: ['import', 'types', 'bun', 'default'],
      extensions: ['.ts', '.tsx', '.d.ts', '.js', '.mjs', '.json', '.css'],
    },
  },
};
