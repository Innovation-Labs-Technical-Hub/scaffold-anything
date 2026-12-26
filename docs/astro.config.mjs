// The documentation site. `cargo xtask docs` writes its pages and builds it.
import starlight from '@astrojs/starlight';
import { defineConfig } from 'astro/config';

const repository = 'https://github.com/Innovation-Labs-Technical-Hub/scaffold-anything';

export default defineConfig({
  // The check of the links in `xtask` expects the same two.
  site: 'https://innovation-labs-technical-hub.github.io',
  base: '/scaffold-anything/',
  trailingSlash: 'always',
  integrations: [
    starlight({
      title: 'scaffold',
      social: [{ icon: 'github', label: 'GitHub', href: repository }],
      components: { Footer: './src/components/Footer.astro' },
      sidebar: [
        {
          label: 'Start',
          items: [
            { label: 'What scaffold is', link: '/' },
            'start/install',
            'start/first-project',
            'start/run',
          ],
        },
        {
          label: 'Guides',
          items: [
            'guides/questions',
            'guides/answers-file',
            'guides/preview-update',
            'guides/doctor',
            'guides/work',
            'guides/own',
            'guides/tenants',
            'guides/agents',
            'guides/deploy',
          ],
        },
        {
          label: 'Reference',
          items: [
            'reference/commands',
            'reference/questions',
            'reference/combinations',
            'reference/layout',
            'reference/settings',
            'reference/versions',
            'reference/words',
          ],
        },
        { label: 'Help', items: ['help/problems', 'help/limits', 'help/report'] },
        {
          label: 'Contribute',
          items: [
            'contribute/setup',
            'contribute/tasks',
            'contribute/change',
            'contribute/how-it-works',
            'contribute/release',
          ],
        },
        { label: 'Release notes', link: `${repository}/releases` },
      ],
    }),
  ],
});
