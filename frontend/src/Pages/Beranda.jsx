import Tata from '../Komponen/Tata';

export default function Beranda({ nama, peran, terjadwal, terbit, gagal }) {
  const kartu = [
    ['Terjadwal', terjadwal, 'border-amber-500'],
    ['Terbit', terbit, 'border-emerald-600'],
    ['Gagal', gagal, 'border-red-600'],
  ];
  return (
    <Tata>
      <header className="motif muncul rounded-3xl p-8 text-white shadow-lg">
        <h1 className="font-tulis text-4xl">Halo, {nama}</h1>
        <p className="mt-2 text-white/80">Kamu masuk sebagai {peran}</p>
      </header>
      <section className="mt-8 grid gap-5 sm:grid-cols-3">
        {kartu.map(([label, angka, garis], i) => (
          <div key={label} style={{ animationDelay: `${i * 100}ms` }}
            className={`muncul rounded-2xl border-t-4 ${garis} bg-white p-6 shadow-md transition hover:-translate-y-1 hover:shadow-xl`}>
            <p className="text-5xl font-bold text-marun">{angka}</p>
            <p className="mt-2 text-sm font-medium">{label}</p>
          </div>
        ))}
      </section>
    </Tata>
  );
}
