<template>
  <header>
    <nav><RouterLink to="/">Inicio</RouterLink> |</nav>
  </header>

  <main>
    <!-- Aquí Vue Router inyecta la página que coincida con la URL actual -->
    <RouterView />
  </main>
</template>
