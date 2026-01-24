/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        whiskey: {
          50: "#fdf8f3",
          100: "#f9ede0",
          200: "#f2d7bc",
          300: "#e9bc8f",
          400: "#de9960",
          500: "#d57d3d",
          600: "#c66532",
          700: "#a5502b",
          800: "#854229",
          900: "#6c3824",
        },
      },
    },
  },
  plugins: [],
};
