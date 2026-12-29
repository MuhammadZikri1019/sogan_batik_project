import { Link, router, usePage } from '@inertiajs/react';

// tambahkan menu baru di sini pada tahap berikutnya
const MENU = [{ nama: 'Beranda', ke: '/' }];

export default function Tata({ children }) {
  const { url } = usePage();
  return (
    <div className="min-h-screen bg-krem text-gray-800 md:flex">
      <aside className="flex items-center gap-4 overflow-x-auto bg-gelap px-5 py-4 text-white md:w-64 md:flex-col md:items-stretch md:py-8">
        <p className="shrink-0 font-tulis text-2xl md:mb-8 md:text-center">Sogan Batik</p>
        <nav className="flex flex-1 gap-2 md:flex-col">
          {MENU.map((m) => (
            <Link key={m.ke} href={m.ke}
              className={`rounded-xl px-4 py-2 font-medium transition ${url === m.ke ? 'bg-marun' : 'hover:bg-white/10'}`}>
              {m.nama}
            </Link>
          ))}
        </nav>
        <button onClick={() => router.post('/logout')}
          className="shrink-0 cursor-pointer rounded-xl border border-white/30 px-4 py-2 hover:bg-white/10">
          Keluar
        </button>
      </aside>
      <main className="flex-1 p-5 md:p-10">{children}</main>
    </div>
  );
}
