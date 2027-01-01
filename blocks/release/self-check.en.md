# Self-check: release without fear

Answer in your own words before you open an answer.

## Why is the backup not the first way back?

### Answer

It brings back the state of then: everything that was written after it is lost. The old program on the database as it is loses nothing.

## The old release starts, sees an unknown migration and stops. Which release should you have changed, and when?

### Answer

The old one, before the new one came out. It has to accept migrations that it does not know, and these may only add.

## Why is copying the database file while the service runs not a backup?

### Answer

Somebody could be writing at that moment. The copy can then hold a bit of the old state and a bit of the new one, and be broken.

## You check a backup, and the answer is `sound, 0 readings`. Is it good?

### Answer

The file is in order, but the data is not there. Perhaps the wrong file was backed up. So the check counts as well.

## How do you give a column a new name without closing the way back?

### Answer

In several releases: add the new column and write both, then read the new one, and drop the old one only when no old release runs any more.
