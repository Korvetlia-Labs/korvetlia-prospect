/** @type {import('tailwindcss').Config} */
export default {
  content: ['./index.html', './src/**/*.{ts,tsx}'],
  darkMode: 'class',
  theme: {
    extend: {
      colors: {
        brand: {
          deep: '#061B49',
          navy: '#07132E',
          electric: '#0866FF',
          cyan: '#25D9FF',
          graphite: '#171D2A',
          neutral: '#8792A6',
        },
      },
      fontFamily: {
        sans: ['Inter', 'system-ui', 'sans-serif'],
      },
    },
  },
  plugins: [],
}
