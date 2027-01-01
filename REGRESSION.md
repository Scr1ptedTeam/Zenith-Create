# Create 0.2.0 Beta 3

Use a disposable creative test world, never a saved game. Each line is a separate horizon-ctl command. Wait for the motor to start before cloning. The two items deliberately do not match a deploying recipe.

```text
tp 0 74 4
command fill -4 71 -2 6 71 6 minecraft:stone_bricks
setblock 0 72 0 create:depot
setblock 0 74 0 create:deployer[facing=down,axis_along_first=true]
setblock -1 74 0 create:creative_motor[facing=east]
tp 0.5 72 3.5
command item replace block 0 74 0 container.0 with minecraft:flint 1
command item replace block 0 72 0 container.0 with minecraft:iron_ingot 1
command clone -1 72 0 0 74 0 -1 72 2
command clone -1 72 0 0 74 2 2 72 0
command clone -1 72 0 3 74 2 -1 72 -4
command tick sprint 12000
```

Wait until `command tick query` reports normal speed. Confirm that there is no memory.grow refusal, stopped group, or InvalidRevision in stderr and that the iron is still in the depot. In the same session, check that rotation and item use still work.

```text
command fill -2 72 -5 5 75 4 minecraft:air
setblock 0 73 0 create:gearshift[axis=x]
setblock -1 73 0 create:creative_motor[facing=east]
setblock 1 73 0 create:shaft[axis=x]
command data get block 1 73 0
setblock 0 74 0 minecraft:redstone_block
command data get block 1 73 0
```

Allow a second for the network to settle before each read. Expect Speed 16 then -16. Remove the motor and redstone, look at (0.5,73.5,1) from (0.5,72,3.5), and right-click with the wrench. The gearshift axis should go from X to Y. Give yourself five experience nuggets and aim into the air. Sneak-use leaves four nuggets and spawns three points. Use again without sneaking and collect all the orbs. Expect fifteen points total starting from zero.

## Results

* b7fad5b, 26.4.1. Beta 2 reproduced the 1024 MiB group failure in the 2800-tick run. Beta 3 completed 12000 accelerated ticks and the interaction checks.
* fbf1ec3 and a397cae, 26.4.1. Beta 3 completed the shorter 3200-tick runs. Wrench, power reversal and orb spawning checked.
* c666da0, 26.3. Compiled and checked with cargo horizon-mod. Gameplay unverified.

The old Wasm bridge leaked a new recipe list whenever the host returned a different Arc. Decoding the same recipes across Wasm calls creates new allocations. The new bridge replaces owned snapshots, compares content during refresh and retains only current tables plus live readers. The limit stays at 1024 MiB.
