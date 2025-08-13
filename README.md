# hook_router

Runs all executable hooks in the directory `qemu.d/<object>/<operation>/<sub_operation>/` (relative to the binary’s directory), piping stdin to each and failing if any exit non‑zero. Make sure to put the binary at `$SYSCONFDIR/libvirt/hooks/qemu`. To be extra clear the binary needs to be renamed to qemu and put in the directory `$SYSCONFDIR/libvirt/hooks`. For normal systems that directory is `/etc/libvirt/hooks/`

- Build: `cargo build --release`
- One liner to build and copy it `cargo build --release && sudo cp -f target/release/hook_router /etc/libvirt/hooks/qemu`
- Layout:
    - `$SYSCONFDIR/libvirt/hooks/`
      - `qemu.d/`
        - `<object>/`
          - `<operation>/`
            - `<sub_operation>/` A directory that contains executables that will be run. 



note: unashamedly copied from https://github.com/PassthroughPOST/VFIO-Tools/blob/master/README.md
- You can put anything you like in the hook, as long as you make sure you start your hook with a hashbang (i.e. #!/bin/bash).
- When you're done setting up your hook, run chmod +x on your hook file to make it executable.
