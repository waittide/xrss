import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from '@/stores/auth'
import ServerLayout from './layouts/ServerLayout.vue'

export const router = createRouter({
  history: createWebHistory(),
  routes: [
    {
      path: '/setup',
      name: 'setup',
      component: () => import('./views/SetupView.vue'),
      meta: { public: true },
    },
    {
      path: '/login',
      name: 'login',
      component: () => import('./views/LoginView.vue'),
      meta: { public: true },
    },
    {
      path: '/',
      component: ServerLayout,
      redirect: '/unread',
      children: [
        {
          path: 'unread',
          name: 'unread',
          component: () => import('./views/ReaderView.vue'),
          props: { mode: 'unread' },
        },
        {
          path: 'starred',
          name: 'starred',
          component: () => import('./views/ReaderView.vue'),
          props: { mode: 'starred' },
        },
        {
          path: 'history',
          name: 'history',
          component: () => import('./views/ReaderView.vue'),
          props: { mode: 'history' },
        },
        {
          path: 'feeds',
          name: 'feeds',
          component: () => import('./views/FeedsView.vue'),
        },
        {
          path: 'categories',
          name: 'categories',
          component: () => import('./views/CategoriesView.vue'),
        },
        {
          path: 'plugins',
          name: 'plugins',
          component: () => import('./views/PluginsView.vue'),
        },
        {
          path: 'opml',
          name: 'opml',
          component: () => import('./views/OpmlView.vue'),
        },
        {
          path: 'settings',
          name: 'settings',
          component: () => import('./views/SettingsView.vue'),
        },
      ],
    },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/unread',
    },
  ],
})

router.beforeEach(async (to) => {
  const auth = useAuthStore()
  if (!auth.initialized) {
    try {
      await auth.bootstrap()
    } catch {
      // allow routing fallback
    }
  }

  if (auth.needsSetup) {
    return to.name === 'setup' ? true : { name: 'setup' }
  }
  if (to.name === 'setup') {
    return auth.isAuthenticated ? { name: 'unread' } : { name: 'login' }
  }
  if (to.meta.public) {
    return auth.isAuthenticated ? { name: 'unread' } : true
  }
  if (!auth.isAuthenticated) {
    return { name: 'login', query: { redirect: to.fullPath } }
  }
  return true
})
