(function(){
 var root=document.documentElement, LANGS=%LANGS%, THEMES=['light','dark','system'], KEY=%KEY%;
 var TABS=%TABS%;
 var PALS=['current','a','b'];
 var st={lang:LANGS[0],theme:'system',tab:TABS[0],pal:'current'};
 function rd(){try{return JSON.parse(localStorage.getItem(KEY)||'{}')}catch(e){return {}}}
 function wr(){try{localStorage.setItem(KEY,JSON.stringify({lang:st.lang,theme:st.theme,pal:st.pal}))}catch(e){}}
 var s=rd();
 if(LANGS.indexOf(s.lang)>=0)st.lang=s.lang;
 else{var nl=((navigator.languages&&navigator.languages[0])||navigator.language||'').slice(0,2).toLowerCase();
  if(LANGS.indexOf(nl)>=0)st.lang=nl;}
 if(THEMES.indexOf(s.theme)>=0)st.theme=s.theme; if(PALS.indexOf(s.pal)>=0)st.pal=s.pal;
 location.hash.replace(/^#/,'').split(/[,;&]/).forEach(function(x){x=x.trim();
  if(LANGS.indexOf(x)>=0)st.lang=x; else if(THEMES.indexOf(x)>=0)st.theme=x; else if(TABS.indexOf(x)>=0)st.tab=x;
  else if(x.indexOf('pal-')===0&&PALS.indexOf(x.slice(4))>=0)st.pal=x.slice(4);});
 function frame(){return document.getElementById('bookFrame')}
 function fit(){var f=frame(); if(!f)return; try{var d=f.contentDocument; if(!d||!d.documentElement)return;
  f.style.height='auto'; var h=Math.max(d.documentElement.scrollHeight,d.body?d.body.scrollHeight:0); if(h>0)f.style.height=(h+4)+'px';}catch(e){}}
 function syncBook(){var f=frame(); if(!f)return; try{var d=f.contentDocument; if(!d||!d.documentElement)return;
  var r=d.documentElement; r.lang=st.lang;
  if(st.theme==='system')r.removeAttribute('data-theme'); else r.setAttribute('data-theme',st.theme);
  r.setAttribute('data-still',''); fit();}catch(e){}}
 function apply(){
  root.lang=st.lang;
  if(st.theme==='system')root.removeAttribute('data-theme'); else root.setAttribute('data-theme',st.theme);
  if(st.pal==='current')root.removeAttribute('data-palette'); else root.setAttribute('data-palette',st.pal);
  [].forEach.call(document.querySelectorAll('[data-setlang]'),function(b){b.setAttribute('aria-pressed',b.getAttribute('data-setlang')===st.lang?'true':'false')});
  [].forEach.call(document.querySelectorAll('[data-setpalette]'),function(b){b.setAttribute('aria-pressed',b.getAttribute('data-setpalette')===st.pal?'true':'false')});
  var tb=document.getElementById('themeBtn'); if(tb){tb.setAttribute('data-theme-state',st.theme);
   [].forEach.call(tb.querySelectorAll('[data-ti]'),function(e){e.style.display=e.getAttribute('data-ti')===st.theme?'':'none'})}
  syncBook();
 }
 function show(id,focus,keep){
  st.tab=id;
  TABS.forEach(function(t){var tab=document.getElementById('tab-'+t),p=document.getElementById('pan-'+t),on=t===id;
   tab.setAttribute('aria-selected',on?'true':'false'); tab.tabIndex=on?0:-1; p.hidden=!on; if(on&&focus)tab.focus();});
  fit(); setTimeout(fit,60);
  if(!keep){try{history.replaceState(null,'','#'+id)}catch(e){}}
 }
 function jump(id){var el=document.getElementById(id); if(!el||TABS.indexOf(id)>=0)return false;
  var p=el.closest('[role=tabpanel]'); if(p)show(p.id.slice(4),false,true);
  for(var d=el.closest('details');d;d=d.parentElement&&d.parentElement.closest('details'))d.open=true;
  fit(); el.scrollIntoView(); return true;}
 function route(){location.hash.replace(/^#/,'').split(/[,;&]/).forEach(function(x){x=x.trim();
  try{x=decodeURIComponent(x)}catch(e){} if(TABS.indexOf(x)>=0)show(x,false,true); else if(x)jump(x);});}
 window.addEventListener('hashchange',route);
 root.classList.remove('no-js');
 document.addEventListener('click',function(e){
  var b=e.target.closest&&e.target.closest('[data-setlang],[data-setpalette],[data-tab],#themeBtn,#printBtn'); if(!b)return;
  if(b.hasAttribute('data-setlang')){st.lang=b.getAttribute('data-setlang');wr();apply();fit();}
  else if(b.hasAttribute('data-setpalette')){st.pal=b.getAttribute('data-setpalette');wr();apply();}
  else if(b.hasAttribute('data-tab')){show(b.getAttribute('data-tab'),false);}
  else if(b.id==='themeBtn'){st.theme=THEMES[(THEMES.indexOf(st.theme)+1)%THEMES.length];wr();apply();}
  else if(b.id==='printBtn'){window.print();}
 });
 var tl=document.querySelector('[role=tablist]');
 tl.addEventListener('keydown',function(e){
  var i=TABS.indexOf(st.tab),n=null;
  if(e.key==='ArrowRight'||e.key==='ArrowDown')n=(i+1)%TABS.length;
  else if(e.key==='ArrowLeft'||e.key==='ArrowUp')n=(i+TABS.length-1)%TABS.length;
  else if(e.key==='Home')n=0; else if(e.key==='End')n=TABS.length-1;
  if(n!==null){e.preventDefault();show(TABS[n],true);}
 });
 var f=frame(); if(f){f.addEventListener('load',function(){syncBook();setTimeout(fit,100);setTimeout(fit,500)});}
 window.addEventListener('resize',fit);
 window.addEventListener('beforeprint',function(){fit()});
 apply(); show(st.tab,false,true); route();
})();
