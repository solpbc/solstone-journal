this folder is a solstone archive. it was made while the format could still
change, so newer ones can be different.

in it are files that somebody chose to save. the journal itself isn't here.

the files are sealed. to open them you need two things:

- the recovery key of the solstone journal that saved them. it's 64 letters and
  numbers, and whoever has that journal was asked to keep it somewhere safe.
- age, version 1.3 or later. it's a free program.

nothing else is needed, not solstone and not the journal.

get age yourself, from https://github.com/FiloSottile/age. don't run a program
that you find on this drive, whatever it's called.

don't change or rename anything in here. you can copy the whole folder.


getting everything back
=======================

these steps are for the terminal, an app that's already on a mac or a linux
computer.

on windows, first copy this folder to the top of the c: disk. then use a linux
terminal (WSL), and get age inside it. for step 1, type
"cd /mnt/c/solstone-archive". your files end up in the linux home folder, so
copy them out when you're done.

if the files came from a linux computer, do all of this on linux. "A.jpg" and
"a.jpg" can be two files there. on most macs and on windows they're one, and
only the last one stays.

do the steps in order, all in one window. commands start further in than the
text around them. type or paste them one line at a time, and press return after
each. in steps 5 to 8, nothing happens until you've entered the line "done".

first, see which age you have. it has to be 1.3 or later.

     age --version

1. go to this folder. type "cd", a space, and drag the folder itself,
   "solstone-archive", into the window. then press return.

2. say where your files should go. it has to be a new folder, on a disk with
   a bit more than twice as much free space as this folder takes up.

     export LC_MESSAGES=C
     out="$HOME/recovered"
     umask 077
     mkdir "$out"

   for another name, change "recovered" and leave the rest. for another disk,
   write the whole path between the quotes, like "/Volumes/photos/recovered" on
   a mac. if it says "File exists", choose another name and do this step again.

3. enter the recovery key, all on one line. it isn't shown while you type.
   capitals, spaces and dashes don't matter.

     printf 'recovery key: '; read -rs key; echo
     key=$(printf %s "$key" | tr a-z A-Z | tr -cd 0-9A-Z | tr OIL 011)
     echo "${#key} characters"

   it has to say 64 characters. if it doesn't, do this step again.

4. turn it into this archive's passphrase. on a mac, write "shasum -a 256"
   instead of "sha256sum".

     printf 'solstone archive trial 1\n%s\n' "$key" | sha256sum

   the passphrase is the 64 letters and numbers it shows, without the dash. at
   the end of this text there's an example to compare with.

5. open the list of keys. it asks for the passphrase from step 4, and doesn't
   show it either. there are two copies of the list, in case one is damaged.

     for list in keys/*.age; do
       age -d -o "$out/keys.txt" "$list" && break
     done

   if the last try gives no error, it worked. if it says "incorrect passphrase"
   for both, go back to step 3. if it keeps saying that, this is another
   journal's key. for any other error, go back to step 1.

   the open keys are now in the new folder, in "keys.txt". if you stop or start
   over, delete that file first, and empty the trash if it went there.

6. open every piece and unpack it. this can take hours, and shows nothing if
   all goes well. it's finished when you can type again.

     find pieces -name '[0-9a-f]*.age' | sort | while read -r piece; do
       age -d -i "$out/keys.txt" -o "$out/piece.tar" "$piece" &&
         tar -xpf "$out/piece.tar" -C "$out" ||
         echo "not everything came out of $piece"
     done

   if it says "not everything came out" for a few pieces, look at the error
   above it.

   "no space left" means that the disk is full. start over from step 2 with
   another disk.

   an error from "tar" means that this disk can't hold some name or link. the
   other files in that piece came out. a disk that's made for macs or for linux
   can hold more of them.

   anything else means that the piece is damaged. what's in the other pieces is
   fine.

   if it says "not everything came out" for every piece, look at the version of
   age again. if it's older than 1.3, get a newer one and do this step again.
   if not, start over from step 1.

7. skip this if "solstone-archive" has no folder called "passwords", or if that
   folder is empty. some zips were saved with the password that opens them. this
   writes each password into a "password.txt" of its own, in the folder that its
   zip came out in. it asks for the passphrase from step 4 once for each
   password.

     for password in passwords/*.age; do
       to="$out/$(basename "$password" .age)/password.txt"
       age -d "$password" | head -n 1 > "$to"
     done

   if it says "incorrect passphrase" even once, let it finish, then do this step
   again. if it keeps saying that, or "age" gives any other error, that password
   is damaged, and its "password.txt" is empty. "No such file" means that its
   zip didn't come out in step 6. either way, go on with the next step.

8. put the big files together. this can take a while too, and shows nothing.

     cd "$out"
     find . -mindepth 3 -maxdepth 3 -path '*/parts/*' | while read -r parts; do
       file="${parts%/parts/*}/$(cat "$parts/path")"
       mkdir -p "$(dirname "$file")"
       cat "$parts"/*-of-* > "$file" && touch -r "$parts/path" "$file"
     done

   the number at the end of a part's name is the size of the whole file, in
   bytes. if a file is smaller than that, the disk is full, or one of its parts
   is missing.

9. remove the keys. anyone who has them can open this archive, and others from
   the same journal.

     rm "$out/keys.txt" "$out/piece.tar"
     unset key

   then close the window. the passphrase is still in it.

keep this archive until you've looked at your files. if the big ones have their
full size, you can remove the "parts" folder that's next to "files".


what you get
============

files that were saved together are in one folder, with a long name. in it:

  files   your files, with their names, folders and dates
  again   files and folders whose name was already taken. what's in them can
          be different, so look at these too
  parts   the parts of big files, before step 8 put them together
  list    what was saved, and what couldn't be, as text. words from your files
          and small copies of photos are here too, but not as separate pictures

there can also be a file called "password.txt", from step 7. it has the password
of the zip that's in "files".


an example
==========

with this made-up recovery key

  0123 4567 89AB CDEF GHJK MNPQ RSTV WXYZ
  0123 4567 89AB CDEF GHJK MNPQ RSTV WXYZ

step 4 gives

  6028d0f2b72a3135de3be7ad9944736b7ce6db59dbe1d52daf5702662833be8a
