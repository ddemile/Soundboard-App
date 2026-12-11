import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import ReactDOM from 'react-dom/client'
import './index.css'
import { Suspense } from 'react';
import { ThemeProvider } from './components/theme-provider';
import Spinner from './components/Spinner';
import App from './App';

const queryClient = new QueryClient()

ReactDOM.createRoot(document.getElementById('root')!).render(
  <QueryClientProvider client={queryClient}>
    <ThemeProvider defaultTheme='system' storageKey="vite-ui-theme">
      <Suspense fallback={<div className='w-screen h-screen bg-white dark:bg-[#181818] flex justify-center items-center'><Spinner /></div>}>
        <App />
      </Suspense>
    </ThemeProvider>
  </QueryClientProvider>
)
