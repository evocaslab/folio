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
 var qi=document.getElementById('q');
 if(qi){
  var sw=document.getElementById('search'),hl=document.getElementById('hits'),nh=document.getElementById('nohits'),cur=-1,hits=[];
  sw.hidden=false;
  function tx(n){var o='';for(var c=n.firstChild;c;c=c.nextSibling){
   if(c.nodeType===3)o+=c.nodeValue; else if(c.nodeType===1){var l=c.getAttribute('data-l'); if(!l||l===st.lang)o+=tx(c);}}
   return o.replace(/\s+/g,' ').trim();}
  function shown(e){for(var n=e;n&&n!==document.body;n=n.parentElement){var l=n.getAttribute('data-l'); if(l&&l!==st.lang)return false;}return true;}
  function mark(i){var o=hl.children; if(cur>=0&&o[cur])o[cur].setAttribute('aria-selected','false');
   cur=i; if(o[i]){o[i].setAttribute('aria-selected','true'); qi.setAttribute('aria-activedescendant',o[i].id); o[i].scrollIntoView({block:'nearest'});}
   else qi.removeAttribute('aria-activedescendant');}
  function clear(){hl.textContent='';hl.hidden=true;nh.hidden=true;qi.setAttribute('aria-expanded','false');hits=[];mark(-1);}
  function go(e){clear();var p=e.closest('[role=tabpanel]'); if(p)show(p.id.slice(4),false,true);
   for(var d=e.closest('details');d;d=d.parentElement&&d.parentElement.closest('details'))d.open=true;
   fit(); e.scrollIntoView({block:'center'}); e.classList.add('hit'); setTimeout(function(){e.classList.remove('hit')},2500);}
  function find(){clear(); var q=qi.value.trim().toLowerCase(); if(q.length<2)return;
   var els=document.querySelectorAll('[role=tabpanel] h2,[role=tabpanel] h3,[role=tabpanel] h4,[role=tabpanel] p,[role=tabpanel] li,[role=tabpanel] td,[role=tabpanel] th,[role=tabpanel] pre,[role=tabpanel] summary');
   var head='';
   for(var i=0;i<els.length&&hits.length<30;i++){var e=els[i];
    if(/^H/.test(e.tagName)){if(shown(e))head=tx(e);}
    if(!shown(e)||e.querySelector('p,li,td,th,pre,summary'))continue;
    var t=tx(e),k=t.toLowerCase().indexOf(q); if(k<0)continue;
    var pn=e.closest('[role=tabpanel]');
    hits.push({e:e,tab:pn.getAttribute('data-title')||'',head:head,snip:(k>40?'…':'')+t.slice(Math.max(0,k-40),k+80)});}
   if(!hits.length){nh.hidden=false;return;}
   hits.forEach(function(h,i){var li=document.createElement('li'); li.id='hit-'+i; li.setAttribute('role','option'); li.setAttribute('aria-selected','false');
    var a=document.createElement('b'); a.textContent=h.tab+(h.head&&h.head!==h.tab?' › '+h.head:''); var s=document.createElement('span'); s.textContent=h.snip;
    li.appendChild(a); li.appendChild(s); hl.appendChild(li);});
   hl.hidden=false; qi.setAttribute('aria-expanded','true');}
  qi.addEventListener('input',find);
  qi.addEventListener('keydown',function(e){
   if(e.key==='ArrowDown'||e.key==='ArrowUp'){if(!hits.length)return; e.preventDefault(); mark(e.key==='ArrowDown'?(cur+1)%hits.length:(cur<=0?hits.length-1:cur-1));}
   else if(e.key==='Enter'){if(hits.length){e.preventDefault();go(hits[cur>=0?cur:0].e);}}
   else if(e.key==='Escape'){if(qi.value||hits.length){e.preventDefault();qi.value='';clear();}}});
  hl.addEventListener('mousedown',function(e){e.preventDefault();});
  hl.addEventListener('click',function(e){var li=e.target.closest('li'); if(li)go(hits[+li.id.slice(4)].e);});
  document.addEventListener('keydown',function(e){
   if(e.key==='/'&&!e.ctrlKey&&!e.metaKey&&!e.altKey&&!/^(INPUT|TEXTAREA|SELECT)$/.test((e.target.tagName||''))){e.preventDefault();qi.focus();qi.select();}});
  document.addEventListener('click',function(e){if(!sw.contains(e.target))clear();});
 }
 apply(); show(st.tab,false,true); route();
})();
