let SessionLoad = 1
let s:so_save = &g:so | let s:siso_save = &g:siso | setg so=0 siso=0 | setl so=-1 siso=-1
let v:this_session=expand("<sfile>:p")
doautoall SessionLoadPre
silent only
silent tabonly
cd ~/rust/xall/src
if expand('%') == '' && !&modified && line('$') <= 1 && getline(1) == ''
  let s:wipebuf = bufnr('%')
endif
let s:shortmess_save = &shortmess
set shortmess+=aoO
badd +72 core/xall.rs
badd +10 core/notify.rs
badd +286 plugins/wallwatch/root.rs
badd +1 core/event.rs
badd +45 traits.rs
badd +229 core/context.rs
badd +36 plugins/wallwatch/settings.rs
badd +84 core/theme.rs
badd +4 plugins/wallwatch/wallwatch.xl
badd +16 core/mod.rs
badd +15 plugins/wallwatch/docs.md
badd +196 core/xconf/parser.rs
badd +16 core/state.rs
badd +1 core/autocomplete.rs
badd +1 plugins/wallwatch/data.rs
badd +17 ~/rust/xall/Cargo.toml
badd +1 ~/rust/xall/src
badd +25 core/cli.rs
badd +7 core/key.rs
badd +12 core/boot.rs
badd +60 core/launcher.rs
badd +19 plugins/wallwatch/editor.rs
badd +1 core/xconf/ast.rs
argglobal
%argdel
$argadd ~/rust/xall/src
set stal=2
tabnew +setlocal\ bufhidden=wipe
tabrewind
edit plugins/wallwatch/root.rs
wincmd t
let s:save_winminheight = &winminheight
let s:save_winminwidth = &winminwidth
set winminheight=0
set winheight=1
set winminwidth=0
set winwidth=1
argglobal
balt traits.rs
setlocal foldmethod=manual
setlocal foldexpr=0
setlocal foldmarker={{{,}}}
setlocal foldignore=#
setlocal foldlevel=0
setlocal foldminlines=1
setlocal foldnestmax=20
setlocal foldenable
silent! normal! zE
let &fdl = &fdl
let s:l = 286 - ((45 * winheight(0) + 28) / 56)
if s:l < 1 | let s:l = 1 | endif
keepjumps exe s:l
normal! zt
keepjumps 286
normal! 0
lcd ~/rust/xall/src
tabnext
edit ~/rust/xall/src/plugins/wallwatch/wallwatch.xl
wincmd t
let s:save_winminheight = &winminheight
let s:save_winminwidth = &winminwidth
set winminheight=0
set winheight=1
set winminwidth=0
set winwidth=1
argglobal
balt ~/rust/xall/src/plugins/wallwatch/root.rs
setlocal foldmethod=manual
setlocal foldexpr=0
setlocal foldmarker={{{,}}}
setlocal foldignore=#
setlocal foldlevel=0
setlocal foldminlines=1
setlocal foldnestmax=20
setlocal foldenable
silent! normal! zE
let &fdl = &fdl
let s:l = 12 - ((11 * winheight(0) + 28) / 57)
if s:l < 1 | let s:l = 1 | endif
keepjumps exe s:l
normal! zt
keepjumps 12
normal! 0
lcd ~/rust/xall/src
tabnext 1
set stal=1
if exists('s:wipebuf') && len(win_findbuf(s:wipebuf)) == 0 && getbufvar(s:wipebuf, '&buftype') isnot# 'terminal'
  silent exe 'bwipe ' . s:wipebuf
endif
unlet! s:wipebuf
set winheight=1 winwidth=20
let &shortmess = s:shortmess_save
let &winminheight = s:save_winminheight
let &winminwidth = s:save_winminwidth
let s:sx = expand("<sfile>:p:r")."x.vim"
if filereadable(s:sx)
  exe "source " . fnameescape(s:sx)
endif
let &g:so = s:so_save | let &g:siso = s:siso_save
set hlsearch
nohlsearch
doautoall SessionLoadPost
unlet SessionLoad
" vim: set ft=vim :
