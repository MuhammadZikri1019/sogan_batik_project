import './app.css';
import { createInertiaApp } from '@inertiajs/react';
import { createRoot } from 'react-dom/client';

createInertiaApp({
  resolve: (nama) => import.meta.glob('./Pages/*.jsx', { eager: true })[`./Pages/${nama}.jsx`],
  setup({ el, App, props }) {
    createRoot(el).render(<App {...props} />);
  },
  progress: { color: '#c89b3c' },
});
