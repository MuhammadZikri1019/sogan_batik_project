import { useForm } from '@inertiajs/react';

const ISIAN = 'mt-1 w-full rounded-xl border border-gray-300 px-4 py-3 font-normal focus:border-marun focus:outline-none focus:ring-4 focus:ring-marun/20';

export default function Login({ pesan }) {
  const { data, setData, post, processing } = useForm({ email: '', sandi: '' });
  const kirim = (e) => {
    e.preventDefault();
    post('/login');
  };
  return (
    <div className="grid min-h-screen bg-krem md:grid-cols-2">
      <section className="motif flex flex-col items-center justify-center px-8 py-16 text-center text-white">
        <p className="text-sm tracking-[.3em]">SEJAK 2004</p>
        <h1 className="muncul mt-4 font-tulis text-5xl md:text-6xl">Sogan Batik</h1>
        <p className="mt-2 text-2xl">Rejodani</p>
        <p className="mt-6 max-w-sm text-white/80">Sekali unggah, sekali siaran. Kelola promosi toko dari satu tempat.</p>
      </section>
      <section className="flex items-center justify-center px-6 py-12">
        <form onSubmit={kirim} className="muncul w-full max-w-sm space-y-4 rounded-3xl bg-white p-8 shadow-xl">
          <h2 className="text-center font-tulis text-3xl text-marun">Selamat datang</h2>
          {pesan && <p role="alert" className="rounded-xl bg-red-50 p-3 text-center text-sm text-red-700">{pesan}</p>}
          <label className="block text-sm font-bold">Email
            <input className={ISIAN} type="email" autoComplete="username" required
              value={data.email} onChange={(e) => setData('email', e.target.value)} />
          </label>
          <label className="block text-sm font-bold">Sandi
            <input className={ISIAN} type="password" autoComplete="current-password" required
              value={data.sandi} onChange={(e) => setData('sandi', e.target.value)} />
          </label>
          <button disabled={processing}
            className="w-full cursor-pointer rounded-full bg-marun py-3 font-bold text-white transition hover:bg-marun-tua disabled:opacity-60">
            {processing ? 'Memeriksa…' : 'Masuk'}
          </button>
        </form>
      </section>
    </div>
  );
}
