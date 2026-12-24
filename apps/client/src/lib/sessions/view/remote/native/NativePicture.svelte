<script lang="ts">
  import type { NativeScreen } from '../../../tunnel/native/screen';
  import { followPlace } from './placement';

  interface Props {
    screen: NativeScreen;
  }

  const { screen }: Props = $props();
</script>

<!-- The app draws the Mac's picture over this place and takes the touches on it (RA-084). -->
<div class="picture" data-native-picture {@attach (element) => followPlace(element, (frame, holes) => { screen.place(frame, holes); })}></div>

<style>
  .picture {
    position: absolute;
    inset: 0;
  }
</style>
