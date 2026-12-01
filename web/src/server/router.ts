import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from '@/stores/auth'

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
      name: 'home',
      component: () => import('./views/WorkspaceView.vue'),
    },
    {
      path: '/settings',
      name: 'settings',
      component: () => import('./views/SettingsView.vue'),
    },
    // Legacy path redirects for existing bookmarks
    { path: '/unread', redirect: '/' },
    { path: '/starred', redirect: { path: '/', query: { filter: 'starred' } } },
    { path: '/history', redirect: { path: '/', query: { filter: 'read' } } },
    { path: '/feeds', redirect: '/' },
    { path: '/categories', redirect: '/' },
    { path: '/plugins', redirect: { path: '/settings', query: { section: 'plugins' } } },
    { path: '/opml', redirect: { path: '/settings', query: { section: 'opml' } } },
    {
      path: '/:pathMatch(.*)*',
      redirect: '/',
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
    return auth.isAuthenticated ? { name: 'home' } : { name: 'login' }
  }
  if (to.meta.public) {
    return auth.isAuthenticated ? { name: 'home' } : true
  }
  if (!auth.isAuthenticated) {
    return { name: 'login', query: { redirect: to.fullPath } }
  }
  return true
})
