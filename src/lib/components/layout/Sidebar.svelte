<script lang="ts">
  import DrawingTools from '$lib/components/annotations/DrawingTools.svelte';
  import AnnotationList from '$lib/components/annotations/AnnotationList.svelte';
</script>

<aside class="sidebar">
  <DrawingTools />
  <div class="divider"></div>
  <AnnotationList />
</aside>

<style>
  .sidebar {
    position: absolute;
    right: 0;
    top: 0;
    bottom: 0;
    width: var(--sidebar-width);
    display: flex;
    flex-direction: column;
    background: rgba(22, 33, 62, 0.88);
    backdrop-filter: blur(24px);
    -webkit-backdrop-filter: blur(24px);
    border-left: 1px solid rgba(42, 53, 80, 0.6);
    z-index: 10;
    animation: slide-in 0.2s ease-out;
  }

  @keyframes slide-in {
    from {
      transform: translateX(20px);
      opacity: 0;
    }
    to {
      transform: translateX(0);
      opacity: 1;
    }
  }

  .divider {
    height: 1px;
    background: rgba(42, 53, 80, 0.6);
    margin: 0 0.75rem;
  }
</style>
