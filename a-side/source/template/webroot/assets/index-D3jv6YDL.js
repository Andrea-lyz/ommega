(function(){const e=document.createElement("link").relList;if(e&&e.supports&&e.supports("modulepreload"))return;for(const i of document.querySelectorAll('link[rel="modulepreload"]'))r(i);new MutationObserver(i=>{for(const n of i)if(n.type==="childList")for(const a of n.addedNodes)a.tagName==="LINK"&&a.rel==="modulepreload"&&r(a)}).observe(document,{childList:!0,subtree:!0});function t(i){const n={};return i.integrity&&(n.integrity=i.integrity),i.referrerPolicy&&(n.referrerPolicy=i.referrerPolicy),i.crossOrigin==="use-credentials"?n.credentials="include":i.crossOrigin==="anonymous"?n.credentials="omit":n.credentials="same-origin",n}function r(i){if(i.ep)return;i.ep=!0;const n=t(i);fetch(i.href,n)}})();function c(o,e,t,r){var i=arguments.length,n=i<3?e:r===null?r=Object.getOwnPropertyDescriptor(e,t):r,a;if(typeof Reflect=="object"&&typeof Reflect.decorate=="function")n=Reflect.decorate(o,e,t,r);else for(var s=o.length-1;s>=0;s--)(a=o[s])&&(n=(i<3?a(n):i>3?a(e,t,n):a(e,t))||n);return i>3&&n&&Object.defineProperty(e,t,n),n}const B=o=>(e,t)=>{t!==void 0?t.addInitializer((()=>{customElements.define(o,e)})):customElements.define(o,e)};const St=globalThis,Zr=St.ShadowRoot&&(St.ShadyCSS===void 0||St.ShadyCSS.nativeShadow)&&"adoptedStyleSheets"in Document.prototype&&"replace"in CSSStyleSheet.prototype,Qr=Symbol(),Ro=new WeakMap;let pi=class{constructor(e,t,r){if(this._$cssResult$=!0,r!==Qr)throw Error("CSSResult is not constructable. Use `unsafeCSS` or `css` instead.");this.cssText=e,this.t=t}get styleSheet(){let e=this.o;const t=this.t;if(Zr&&e===void 0){const r=t!==void 0&&t.length===1;r&&(e=Ro.get(t)),e===void 0&&((this.o=e=new CSSStyleSheet).replaceSync(this.cssText),r&&Ro.set(t,e))}return e}toString(){return this.cssText}};const cn=o=>new pi(typeof o=="string"?o:o+"",void 0,Qr),C=(o,...e)=>{const t=o.length===1?o[0]:e.reduce(((r,i,n)=>r+(a=>{if(a._$cssResult$===!0)return a.cssText;if(typeof a=="number")return a;throw Error("Value passed to 'css' function must be a 'css' function result: "+a+". Use 'unsafeCSS' to pass non-literal values, but take care to ensure page security.")})(i)+o[n+1]),o[0]);return new pi(t,o,Qr)},dn=(o,e)=>{if(Zr)o.adoptedStyleSheets=e.map((t=>t instanceof CSSStyleSheet?t:t.styleSheet));else for(const t of e){const r=document.createElement("style"),i=St.litNonce;i!==void 0&&r.setAttribute("nonce",i),r.textContent=t.cssText,o.appendChild(r)}},Lo=Zr?o=>o:o=>o instanceof CSSStyleSheet?(e=>{let t="";for(const r of e.cssRules)t+=r.cssText;return cn(t)})(o):o;const{is:un,defineProperty:hn,getOwnPropertyDescriptor:pn,getOwnPropertyNames:mn,getOwnPropertySymbols:fn,getPrototypeOf:vn}=Object,Ut=globalThis,Oo=Ut.trustedTypes,gn=Oo?Oo.emptyScript:"",bn=Ut.reactiveElementPolyfillSupport,Ge=(o,e)=>o,Rt={toAttribute(o,e){switch(e){case Boolean:o=o?gn:null;break;case Object:case Array:o=o==null?o:JSON.stringify(o)}return o},fromAttribute(o,e){let t=o;switch(e){case Boolean:t=o!==null;break;case Number:t=o===null?null:Number(o);break;case Object:case Array:try{t=JSON.parse(o)}catch{t=null}}return t}},Jr=(o,e)=>!un(o,e),Po={attribute:!0,type:String,converter:Rt,reflect:!1,useDefault:!1,hasChanged:Jr};Symbol.metadata??=Symbol("metadata"),Ut.litPropertyMetadata??=new WeakMap;let Pe=class extends HTMLElement{static addInitializer(e){this._$Ei(),(this.l??=[]).push(e)}static get observedAttributes(){return this.finalize(),this._$Eh&&[...this._$Eh.keys()]}static createProperty(e,t=Po){if(t.state&&(t.attribute=!1),this._$Ei(),this.prototype.hasOwnProperty(e)&&((t=Object.create(t)).wrapped=!0),this.elementProperties.set(e,t),!t.noAccessor){const r=Symbol(),i=this.getPropertyDescriptor(e,r,t);i!==void 0&&hn(this.prototype,e,i)}}static getPropertyDescriptor(e,t,r){const{get:i,set:n}=pn(this.prototype,e)??{get(){return this[t]},set(a){this[t]=a}};return{get:i,set(a){const s=i?.call(this);n?.call(this,a),this.requestUpdate(e,s,r)},configurable:!0,enumerable:!0}}static getPropertyOptions(e){return this.elementProperties.get(e)??Po}static _$Ei(){if(this.hasOwnProperty(Ge("elementProperties")))return;const e=vn(this);e.finalize(),e.l!==void 0&&(this.l=[...e.l]),this.elementProperties=new Map(e.elementProperties)}static finalize(){if(this.hasOwnProperty(Ge("finalized")))return;if(this.finalized=!0,this._$Ei(),this.hasOwnProperty(Ge("properties"))){const t=this.properties,r=[...mn(t),...fn(t)];for(const i of r)this.createProperty(i,t[i])}const e=this[Symbol.metadata];if(e!==null){const t=litPropertyMetadata.get(e);if(t!==void 0)for(const[r,i]of t)this.elementProperties.set(r,i)}this._$Eh=new Map;for(const[t,r]of this.elementProperties){const i=this._$Eu(t,r);i!==void 0&&this._$Eh.set(i,t)}this.elementStyles=this.finalizeStyles(this.styles)}static finalizeStyles(e){const t=[];if(Array.isArray(e)){const r=new Set(e.flat(1/0).reverse());for(const i of r)t.unshift(Lo(i))}else e!==void 0&&t.push(Lo(e));return t}static _$Eu(e,t){const r=t.attribute;return r===!1?void 0:typeof r=="string"?r:typeof e=="string"?e.toLowerCase():void 0}constructor(){super(),this._$Ep=void 0,this.isUpdatePending=!1,this.hasUpdated=!1,this._$Em=null,this._$Ev()}_$Ev(){this._$ES=new Promise((e=>this.enableUpdating=e)),this._$AL=new Map,this._$E_(),this.requestUpdate(),this.constructor.l?.forEach((e=>e(this)))}addController(e){(this._$EO??=new Set).add(e),this.renderRoot!==void 0&&this.isConnected&&e.hostConnected?.()}removeController(e){this._$EO?.delete(e)}_$E_(){const e=new Map,t=this.constructor.elementProperties;for(const r of t.keys())this.hasOwnProperty(r)&&(e.set(r,this[r]),delete this[r]);e.size>0&&(this._$Ep=e)}createRenderRoot(){const e=this.shadowRoot??this.attachShadow(this.constructor.shadowRootOptions);return dn(e,this.constructor.elementStyles),e}connectedCallback(){this.renderRoot??=this.createRenderRoot(),this.enableUpdating(!0),this._$EO?.forEach((e=>e.hostConnected?.()))}enableUpdating(e){}disconnectedCallback(){this._$EO?.forEach((e=>e.hostDisconnected?.()))}attributeChangedCallback(e,t,r){this._$AK(e,r)}_$ET(e,t){const r=this.constructor.elementProperties.get(e),i=this.constructor._$Eu(e,r);if(i!==void 0&&r.reflect===!0){const n=(r.converter?.toAttribute!==void 0?r.converter:Rt).toAttribute(t,r.type);this._$Em=e,n==null?this.removeAttribute(i):this.setAttribute(i,n),this._$Em=null}}_$AK(e,t){const r=this.constructor,i=r._$Eh.get(e);if(i!==void 0&&this._$Em!==i){const n=r.getPropertyOptions(i),a=typeof n.converter=="function"?{fromAttribute:n.converter}:n.converter?.fromAttribute!==void 0?n.converter:Rt;this._$Em=i;const s=a.fromAttribute(t,n.type);this[i]=s??this._$Ej?.get(i)??s,this._$Em=null}}requestUpdate(e,t,r){if(e!==void 0){const i=this.constructor,n=this[e];if(r??=i.getPropertyOptions(e),!((r.hasChanged??Jr)(n,t)||r.useDefault&&r.reflect&&n===this._$Ej?.get(e)&&!this.hasAttribute(i._$Eu(e,r))))return;this.C(e,t,r)}this.isUpdatePending===!1&&(this._$ES=this._$EP())}C(e,t,{useDefault:r,reflect:i,wrapped:n},a){r&&!(this._$Ej??=new Map).has(e)&&(this._$Ej.set(e,a??t??this[e]),n!==!0||a!==void 0)||(this._$AL.has(e)||(this.hasUpdated||r||(t=void 0),this._$AL.set(e,t)),i===!0&&this._$Em!==e&&(this._$Eq??=new Set).add(e))}async _$EP(){this.isUpdatePending=!0;try{await this._$ES}catch(t){Promise.reject(t)}const e=this.scheduleUpdate();return e!=null&&await e,!this.isUpdatePending}scheduleUpdate(){return this.performUpdate()}performUpdate(){if(!this.isUpdatePending)return;if(!this.hasUpdated){if(this.renderRoot??=this.createRenderRoot(),this._$Ep){for(const[i,n]of this._$Ep)this[i]=n;this._$Ep=void 0}const r=this.constructor.elementProperties;if(r.size>0)for(const[i,n]of r){const{wrapped:a}=n,s=this[i];a!==!0||this._$AL.has(i)||s===void 0||this.C(i,void 0,n,s)}}let e=!1;const t=this._$AL;try{e=this.shouldUpdate(t),e?(this.willUpdate(t),this._$EO?.forEach((r=>r.hostUpdate?.())),this.update(t)):this._$EM()}catch(r){throw e=!1,this._$EM(),r}e&&this._$AE(t)}willUpdate(e){}_$AE(e){this._$EO?.forEach((t=>t.hostUpdated?.())),this.hasUpdated||(this.hasUpdated=!0,this.firstUpdated(e)),this.updated(e)}_$EM(){this._$AL=new Map,this.isUpdatePending=!1}get updateComplete(){return this.getUpdateComplete()}getUpdateComplete(){return this._$ES}shouldUpdate(e){return!0}update(e){this._$Eq&&=this._$Eq.forEach((t=>this._$ET(t,this[t]))),this._$EM()}updated(e){}firstUpdated(e){}};Pe.elementStyles=[],Pe.shadowRootOptions={mode:"open"},Pe[Ge("elementProperties")]=new Map,Pe[Ge("finalized")]=new Map,bn?.({ReactiveElement:Pe}),(Ut.reactiveElementVersions??=[]).push("2.1.1");const yn={attribute:!0,type:String,converter:Rt,reflect:!1,hasChanged:Jr},xn=(o=yn,e,t)=>{const{kind:r,metadata:i}=t;let n=globalThis.litPropertyMetadata.get(i);if(n===void 0&&globalThis.litPropertyMetadata.set(i,n=new Map),r==="setter"&&((o=Object.create(o)).wrapped=!0),n.set(t.name,o),r==="accessor"){const{name:a}=t;return{set(s){const l=e.get.call(this);e.set.call(this,s),this.requestUpdate(a,l,o)},init(s){return s!==void 0&&this.C(a,void 0,o,s),s}}}if(r==="setter"){const{name:a}=t;return function(s){const l=this[a];e.call(this,s),this.requestUpdate(a,l,o)}}throw Error("Unsupported decorator location: "+r)};function h(o){return(e,t)=>typeof t=="object"?xn(o,e,t):((r,i,n)=>{const a=i.hasOwnProperty(n);return i.constructor.createProperty(n,r),a?Object.getOwnPropertyDescriptor(i,n):void 0})(o,e,t)}function F(o){return h({...o,state:!0,attribute:!1})}const Vt=(o,e,t)=>(t.configurable=!0,t.enumerable=!0,Reflect.decorate&&typeof e!="object"&&Object.defineProperty(o,e,t),t);function L(o,e){return(t,r,i)=>{const n=a=>a.renderRoot?.querySelector(o)??null;return Vt(t,r,{get(){return n(this)}})}}let _n;function wn(o){return(e,t)=>Vt(e,t,{get(){return(this.renderRoot??(_n??=document.createDocumentFragment())).querySelectorAll(o)}})}function fe(o){return(e,t)=>{const{slot:r,selector:i}=o??{},n="slot"+(r?`[name=${r}]`:":not([name])");return Vt(e,t,{get(){const a=this.renderRoot?.querySelector(n),s=a?.assignedElements(o)??[];return i===void 0?s:s.filter((l=>l.matches(i)))}})}}function kn(o){return(e,t)=>{const{slot:r}=o??{},i="slot"+(r?`[name=${r}]`:":not([name])");return Vt(e,t,{get(){return this.renderRoot?.querySelector(i)?.assignedNodes(o)??[]}})}}const eo=globalThis,Lt=eo.trustedTypes,zo=Lt?Lt.createPolicy("lit-html",{createHTML:o=>o}):void 0,mi="$lit$",be=`lit$${Math.random().toFixed(9).slice(2)}$`,fi="?"+be,En=`<${fi}>`,$e=document,et=()=>$e.createComment(""),tt=o=>o===null||typeof o!="object"&&typeof o!="function",to=Array.isArray,$n=o=>to(o)||typeof o?.[Symbol.iterator]=="function",tr=`[ 	
\f\r]`,Ne=/<(?:(!--|\/[^a-zA-Z])|(\/?[a-zA-Z][^>\s]*)|(\/?$))/g,Bo=/-->/g,Mo=/>/g,_e=RegExp(`>|${tr}(?:([^\\s"'>=/]+)(${tr}*=${tr}*(?:[^ 	
\f\r"'\`<>=]|("|')|))|$)`,"g"),Do=/'/g,No=/"/g,vi=/^(?:script|style|textarea|title)$/i,An=o=>(e,...t)=>({_$litType$:o,strings:e,values:t}),x=An(1),Z=Symbol.for("lit-noChange"),f=Symbol.for("lit-nothing"),Fo=new WeakMap,we=$e.createTreeWalker($e,129);function gi(o,e){if(!to(o)||!o.hasOwnProperty("raw"))throw Error("invalid template strings array");return zo!==void 0?zo.createHTML(e):e}const Cn=(o,e)=>{const t=o.length-1,r=[];let i,n=e===2?"<svg>":e===3?"<math>":"",a=Ne;for(let s=0;s<t;s++){const l=o[s];let u,d,p=-1,m=0;for(;m<l.length&&(a.lastIndex=m,d=a.exec(l),d!==null);)m=a.lastIndex,a===Ne?d[1]==="!--"?a=Bo:d[1]!==void 0?a=Mo:d[2]!==void 0?(vi.test(d[2])&&(i=RegExp("</"+d[2],"g")),a=_e):d[3]!==void 0&&(a=_e):a===_e?d[0]===">"?(a=i??Ne,p=-1):d[1]===void 0?p=-2:(p=a.lastIndex-d[2].length,u=d[1],a=d[3]===void 0?_e:d[3]==='"'?No:Do):a===No||a===Do?a=_e:a===Bo||a===Mo?a=Ne:(a=_e,i=void 0);const v=a===_e&&o[s+1].startsWith("/>")?" ":"";n+=a===Ne?l+En:p>=0?(r.push(u),l.slice(0,p)+mi+l.slice(p)+be+v):l+be+(p===-2?s:v)}return[gi(o,n+(o[t]||"<?>")+(e===2?"</svg>":e===3?"</math>":"")),r]};let fr=class bi{constructor({strings:e,_$litType$:t},r){let i;this.parts=[];let n=0,a=0;const s=e.length-1,l=this.parts,[u,d]=Cn(e,t);if(this.el=bi.createElement(u,r),we.currentNode=this.el.content,t===2||t===3){const p=this.el.content.firstChild;p.replaceWith(...p.childNodes)}for(;(i=we.nextNode())!==null&&l.length<s;){if(i.nodeType===1){if(i.hasAttributes())for(const p of i.getAttributeNames())if(p.endsWith(mi)){const m=d[a++],v=i.getAttribute(p).split(be),g=/([.?@])?(.*)/.exec(m);l.push({type:1,index:n,name:g[2],strings:v,ctor:g[1]==="."?In:g[1]==="?"?Sn:g[1]==="@"?Rn:Wt}),i.removeAttribute(p)}else p.startsWith(be)&&(l.push({type:6,index:n}),i.removeAttribute(p));if(vi.test(i.tagName)){const p=i.textContent.split(be),m=p.length-1;if(m>0){i.textContent=Lt?Lt.emptyScript:"";for(let v=0;v<m;v++)i.append(p[v],et()),we.nextNode(),l.push({type:2,index:++n});i.append(p[m],et())}}}else if(i.nodeType===8)if(i.data===fi)l.push({type:2,index:n});else{let p=-1;for(;(p=i.data.indexOf(be,p+1))!==-1;)l.push({type:7,index:n}),p+=be.length-1}n++}}static createElement(e,t){const r=$e.createElement("template");return r.innerHTML=e,r}};function Be(o,e,t=o,r){if(e===Z)return e;let i=r!==void 0?t._$Co?.[r]:t._$Cl;const n=tt(e)?void 0:e._$litDirective$;return i?.constructor!==n&&(i?._$AO?.(!1),n===void 0?i=void 0:(i=new n(o),i._$AT(o,t,r)),r!==void 0?(t._$Co??=[])[r]=i:t._$Cl=i),i!==void 0&&(e=Be(o,i._$AS(o,e.values),i,r)),e}let Tn=class{constructor(e,t){this._$AV=[],this._$AN=void 0,this._$AD=e,this._$AM=t}get parentNode(){return this._$AM.parentNode}get _$AU(){return this._$AM._$AU}u(e){const{el:{content:t},parts:r}=this._$AD,i=(e?.creationScope??$e).importNode(t,!0);we.currentNode=i;let n=we.nextNode(),a=0,s=0,l=r[0];for(;l!==void 0;){if(a===l.index){let u;l.type===2?u=new nt(n,n.nextSibling,this,e):l.type===1?u=new l.ctor(n,l.name,l.strings,this,e):l.type===6&&(u=new Ln(n,this,e)),this._$AV.push(u),l=r[++s]}a!==l?.index&&(n=we.nextNode(),a++)}return we.currentNode=$e,i}p(e){let t=0;for(const r of this._$AV)r!==void 0&&(r.strings!==void 0?(r._$AI(e,r,t),t+=r.strings.length-2):r._$AI(e[t])),t++}};class nt{get _$AU(){return this._$AM?._$AU??this._$Cv}constructor(e,t,r,i){this.type=2,this._$AH=f,this._$AN=void 0,this._$AA=e,this._$AB=t,this._$AM=r,this.options=i,this._$Cv=i?.isConnected??!0}get parentNode(){let e=this._$AA.parentNode;const t=this._$AM;return t!==void 0&&e?.nodeType===11&&(e=t.parentNode),e}get startNode(){return this._$AA}get endNode(){return this._$AB}_$AI(e,t=this){e=Be(this,e,t),tt(e)?e===f||e==null||e===""?(this._$AH!==f&&this._$AR(),this._$AH=f):e!==this._$AH&&e!==Z&&this._(e):e._$litType$!==void 0?this.$(e):e.nodeType!==void 0?this.T(e):$n(e)?this.k(e):this._(e)}O(e){return this._$AA.parentNode.insertBefore(e,this._$AB)}T(e){this._$AH!==e&&(this._$AR(),this._$AH=this.O(e))}_(e){this._$AH!==f&&tt(this._$AH)?this._$AA.nextSibling.data=e:this.T($e.createTextNode(e)),this._$AH=e}$(e){const{values:t,_$litType$:r}=e,i=typeof r=="number"?this._$AC(e):(r.el===void 0&&(r.el=fr.createElement(gi(r.h,r.h[0]),this.options)),r);if(this._$AH?._$AD===i)this._$AH.p(t);else{const n=new Tn(i,this),a=n.u(this.options);n.p(t),this.T(a),this._$AH=n}}_$AC(e){let t=Fo.get(e.strings);return t===void 0&&Fo.set(e.strings,t=new fr(e)),t}k(e){to(this._$AH)||(this._$AH=[],this._$AR());const t=this._$AH;let r,i=0;for(const n of e)i===t.length?t.push(r=new nt(this.O(et()),this.O(et()),this,this.options)):r=t[i],r._$AI(n),i++;i<t.length&&(this._$AR(r&&r._$AB.nextSibling,i),t.length=i)}_$AR(e=this._$AA.nextSibling,t){for(this._$AP?.(!1,!0,t);e!==this._$AB;){const r=e.nextSibling;e.remove(),e=r}}setConnected(e){this._$AM===void 0&&(this._$Cv=e,this._$AP?.(e))}}let Wt=class{get tagName(){return this.element.tagName}get _$AU(){return this._$AM._$AU}constructor(e,t,r,i,n){this.type=1,this._$AH=f,this._$AN=void 0,this.element=e,this.name=t,this._$AM=i,this.options=n,r.length>2||r[0]!==""||r[1]!==""?(this._$AH=Array(r.length-1).fill(new String),this.strings=r):this._$AH=f}_$AI(e,t=this,r,i){const n=this.strings;let a=!1;if(n===void 0)e=Be(this,e,t,0),a=!tt(e)||e!==this._$AH&&e!==Z,a&&(this._$AH=e);else{const s=e;let l,u;for(e=n[0],l=0;l<n.length-1;l++)u=Be(this,s[r+l],t,l),u===Z&&(u=this._$AH[l]),a||=!tt(u)||u!==this._$AH[l],u===f?e=f:e!==f&&(e+=(u??"")+n[l+1]),this._$AH[l]=u}a&&!i&&this.j(e)}j(e){e===f?this.element.removeAttribute(this.name):this.element.setAttribute(this.name,e??"")}};class In extends Wt{constructor(){super(...arguments),this.type=3}j(e){this.element[this.name]=e===f?void 0:e}}let Sn=class extends Wt{constructor(){super(...arguments),this.type=4}j(e){this.element.toggleAttribute(this.name,!!e&&e!==f)}},Rn=class extends Wt{constructor(e,t,r,i,n){super(e,t,r,i,n),this.type=5}_$AI(e,t=this){if((e=Be(this,e,t,0)??f)===Z)return;const r=this._$AH,i=e===f&&r!==f||e.capture!==r.capture||e.once!==r.once||e.passive!==r.passive,n=e!==f&&(r===f||i);i&&this.element.removeEventListener(this.name,this,r),n&&this.element.addEventListener(this.name,this,e),this._$AH=e}handleEvent(e){typeof this._$AH=="function"?this._$AH.call(this.options?.host??this.element,e):this._$AH.handleEvent(e)}},Ln=class{constructor(e,t,r){this.element=e,this.type=6,this._$AN=void 0,this._$AM=t,this.options=r}get _$AU(){return this._$AM._$AU}_$AI(e){Be(this,e)}};const On=eo.litHtmlPolyfillSupport;On?.(fr,nt),(eo.litHtmlVersions??=[]).push("3.3.1");const yi=(o,e,t)=>{const r=t?.renderBefore??e;let i=r._$litPart$;if(i===void 0){const n=t?.renderBefore??null;r._$litPart$=i=new nt(e.insertBefore(et(),n),n,void 0,t??{})}return i._$AI(o),i};const ro=globalThis;let S=class extends Pe{constructor(){super(...arguments),this.renderOptions={host:this},this._$Do=void 0}createRenderRoot(){const e=super.createRenderRoot();return this.renderOptions.renderBefore??=e.firstChild,e}update(e){const t=this.render();this.hasUpdated||(this.renderOptions.isConnected=this.isConnected),super.update(e),this._$Do=yi(t,this.renderRoot,this.renderOptions)}connectedCallback(){super.connectedCallback(),this._$Do?.setConnected(!0)}disconnectedCallback(){super.disconnectedCallback(),this._$Do?.setConnected(!1)}render(){return Z}};S._$litElement$=!0,S.finalized=!0,ro.litElementHydrateSupport?.({LitElement:S});const Pn=ro.litElementPolyfillSupport;Pn?.({LitElement:S});(ro.litElementVersions??=[]).push("4.2.1");class zn extends S{render(){return x`<slot></slot>`}connectedCallback(){if(super.connectedCallback(),this.getAttribute("aria-hidden")==="false"){this.removeAttribute("aria-hidden");return}this.setAttribute("aria-hidden","true")}}const Bn=C`:host{font-size:var(--md-icon-size, 24px);width:var(--md-icon-size, 24px);height:var(--md-icon-size, 24px);color:inherit;font-variation-settings:inherit;font-weight:400;font-family:var(--md-icon-font, Material Symbols Outlined);display:inline-flex;font-style:normal;place-items:center;place-content:center;line-height:1;overflow:hidden;letter-spacing:normal;text-transform:none;user-select:none;white-space:nowrap;word-wrap:normal;flex-shrink:0;-webkit-font-smoothing:antialiased;text-rendering:optimizeLegibility;-moz-osx-font-smoothing:grayscale}::slotted(svg){fill:currentColor}::slotted(*){height:100%;width:100%}
`;let vr=class extends zn{};vr.styles=[Bn];vr=c([B("md-icon")],vr);class Mn extends S{connectedCallback(){super.connectedCallback(),this.setAttribute("aria-hidden","true")}render(){return x`<span class="shadow"></span>`}}const Dn=C`:host,.shadow,.shadow::before,.shadow::after{border-radius:inherit;inset:0;position:absolute;transition-duration:inherit;transition-property:inherit;transition-timing-function:inherit}:host{display:flex;pointer-events:none;transition-property:box-shadow,opacity}.shadow::before,.shadow::after{content:"";transition-property:box-shadow,opacity;--_level: var(--md-elevation-level, 0);--_shadow-color: var(--md-elevation-shadow-color, var(--md-sys-color-shadow, #000))}.shadow::before{box-shadow:0px calc(1px*(clamp(0,var(--_level),1) + clamp(0,var(--_level) - 3,1) + 2*clamp(0,var(--_level) - 4,1))) calc(1px*(2*clamp(0,var(--_level),1) + clamp(0,var(--_level) - 2,1) + clamp(0,var(--_level) - 4,1))) 0px var(--_shadow-color);opacity:.3}.shadow::after{box-shadow:0px calc(1px*(clamp(0,var(--_level),1) + clamp(0,var(--_level) - 1,1) + 2*clamp(0,var(--_level) - 2,3))) calc(1px*(3*clamp(0,var(--_level),2) + 2*clamp(0,var(--_level) - 2,3))) calc(1px*(clamp(0,var(--_level),4) + 2*clamp(0,var(--_level) - 4,1))) var(--_shadow-color);opacity:.15}
`;let gr=class extends Mn{};gr.styles=[Dn];gr=c([B("md-elevation")],gr);const xi=Symbol("attachableController");let _i;_i=new MutationObserver(o=>{for(const e of o)e.target[xi]?.hostConnected()});class wi{get htmlFor(){return this.host.getAttribute("for")}set htmlFor(e){e===null?this.host.removeAttribute("for"):this.host.setAttribute("for",e)}get control(){return this.host.hasAttribute("for")?!this.htmlFor||!this.host.isConnected?null:this.host.getRootNode().querySelector(`#${this.htmlFor}`):this.currentControl||this.host.parentElement}set control(e){e?this.attach(e):this.detach()}constructor(e,t){this.host=e,this.onControlChange=t,this.currentControl=null,e.addController(this),e[xi]=this,_i?.observe(e,{attributeFilter:["for"]})}attach(e){e!==this.currentControl&&(this.setCurrentControl(e),this.host.removeAttribute("for"))}detach(){this.setCurrentControl(null),this.host.setAttribute("for","")}hostConnected(){this.setCurrentControl(this.control)}hostDisconnected(){this.setCurrentControl(null)}setCurrentControl(e){this.onControlChange(this.currentControl,e),this.currentControl=e}}const Nn=["focusin","focusout","pointerdown"];class oo extends S{constructor(){super(...arguments),this.visible=!1,this.inward=!1,this.attachableController=new wi(this,this.onControlChange.bind(this))}get htmlFor(){return this.attachableController.htmlFor}set htmlFor(e){this.attachableController.htmlFor=e}get control(){return this.attachableController.control}set control(e){this.attachableController.control=e}attach(e){this.attachableController.attach(e)}detach(){this.attachableController.detach()}connectedCallback(){super.connectedCallback(),this.setAttribute("aria-hidden","true")}handleEvent(e){if(!e[qo]){switch(e.type){default:return;case"focusin":this.visible=this.control?.matches(":focus-visible")??!1;break;case"focusout":case"pointerdown":this.visible=!1;break}e[qo]=!0}}onControlChange(e,t){for(const r of Nn)e?.removeEventListener(r,this),t?.addEventListener(r,this)}update(e){e.has("visible")&&this.dispatchEvent(new Event("visibility-changed")),super.update(e)}}c([h({type:Boolean,reflect:!0})],oo.prototype,"visible",void 0);c([h({type:Boolean,reflect:!0})],oo.prototype,"inward",void 0);const qo=Symbol("handledByFocusRing");const Fn=C`:host{animation-delay:0s,calc(var(--md-focus-ring-duration, 600ms)*.25);animation-duration:calc(var(--md-focus-ring-duration, 600ms)*.25),calc(var(--md-focus-ring-duration, 600ms)*.75);animation-timing-function:cubic-bezier(0.2, 0, 0, 1);box-sizing:border-box;color:var(--md-focus-ring-color, var(--md-sys-color-secondary, #625b71));display:none;pointer-events:none;position:absolute}:host([visible]){display:flex}:host(:not([inward])){animation-name:outward-grow,outward-shrink;border-end-end-radius:calc(var(--md-focus-ring-shape-end-end, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) + var(--md-focus-ring-outward-offset, 2px));border-end-start-radius:calc(var(--md-focus-ring-shape-end-start, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) + var(--md-focus-ring-outward-offset, 2px));border-start-end-radius:calc(var(--md-focus-ring-shape-start-end, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) + var(--md-focus-ring-outward-offset, 2px));border-start-start-radius:calc(var(--md-focus-ring-shape-start-start, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) + var(--md-focus-ring-outward-offset, 2px));inset:calc(-1*var(--md-focus-ring-outward-offset, 2px));outline:var(--md-focus-ring-width, 3px) solid currentColor}:host([inward]){animation-name:inward-grow,inward-shrink;border-end-end-radius:calc(var(--md-focus-ring-shape-end-end, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) - var(--md-focus-ring-inward-offset, 0px));border-end-start-radius:calc(var(--md-focus-ring-shape-end-start, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) - var(--md-focus-ring-inward-offset, 0px));border-start-end-radius:calc(var(--md-focus-ring-shape-start-end, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) - var(--md-focus-ring-inward-offset, 0px));border-start-start-radius:calc(var(--md-focus-ring-shape-start-start, var(--md-focus-ring-shape, var(--md-sys-shape-corner-full, 9999px))) - var(--md-focus-ring-inward-offset, 0px));border:var(--md-focus-ring-width, 3px) solid currentColor;inset:var(--md-focus-ring-inward-offset, 0px)}@keyframes outward-grow{from{outline-width:0}to{outline-width:var(--md-focus-ring-active-width, 8px)}}@keyframes outward-shrink{from{outline-width:var(--md-focus-ring-active-width, 8px)}}@keyframes inward-grow{from{border-width:0}to{border-width:var(--md-focus-ring-active-width, 8px)}}@keyframes inward-shrink{from{border-width:var(--md-focus-ring-active-width, 8px)}}@media(prefers-reduced-motion){:host{animation:none}}
`;let br=class extends oo{};br.styles=[Fn];br=c([B("md-focus-ring")],br);const ge={ATTRIBUTE:1,PROPERTY:3,BOOLEAN_ATTRIBUTE:4},io=o=>(...e)=>({_$litDirective$:o,values:e});let no=class{constructor(e){}get _$AU(){return this._$AM._$AU}_$AT(e,t,r){this._$Ct=e,this._$AM=t,this._$Ci=r}_$AS(e,t){return this.update(e,t)}update(e,t){return this.render(...t)}};const J=io(class extends no{constructor(o){if(super(o),o.type!==ge.ATTRIBUTE||o.name!=="class"||o.strings?.length>2)throw Error("`classMap()` can only be used in the `class` attribute and must be the only part in the attribute.")}render(o){return" "+Object.keys(o).filter((e=>o[e])).join(" ")+" "}update(o,[e]){if(this.st===void 0){this.st=new Set,o.strings!==void 0&&(this.nt=new Set(o.strings.join(" ").split(/\s/).filter((r=>r!==""))));for(const r in e)e[r]&&!this.nt?.has(r)&&this.st.add(r);return this.render(e)}const t=o.element.classList;for(const r of this.st)r in e||(t.remove(r),this.st.delete(r));for(const r in e){const i=!!e[r];i===this.st.has(r)||this.nt?.has(r)||(i?(t.add(r),this.st.add(r)):(t.remove(r),this.st.delete(r)))}return Z}});const ae={STANDARD:"cubic-bezier(0.2, 0, 0, 1)",EMPHASIZED:"cubic-bezier(.3,0,0,1)",EMPHASIZED_ACCELERATE:"cubic-bezier(.3,0,.8,.15)"};function qn(){let o=null;return{start(){return o?.abort(),o=new AbortController,o.signal},finish(){o=null}}}const Hn=450,Ho=225,Un=.2,Vn=10,Wn=75,jn=.35,Kn="::after",Yn="forwards";var W;(function(o){o[o.INACTIVE=0]="INACTIVE",o[o.TOUCH_DELAY=1]="TOUCH_DELAY",o[o.HOLDING=2]="HOLDING",o[o.WAITING_FOR_CLICK=3]="WAITING_FOR_CLICK"})(W||(W={}));const Gn=["click","contextmenu","pointercancel","pointerdown","pointerenter","pointerleave","pointerup"],Xn=150,Zn=window.matchMedia("(forced-colors: active)");class at extends S{constructor(){super(...arguments),this.disabled=!1,this.hovered=!1,this.pressed=!1,this.rippleSize="",this.rippleScale="",this.initialSize=0,this.state=W.INACTIVE,this.attachableController=new wi(this,this.onControlChange.bind(this))}get htmlFor(){return this.attachableController.htmlFor}set htmlFor(e){this.attachableController.htmlFor=e}get control(){return this.attachableController.control}set control(e){this.attachableController.control=e}attach(e){this.attachableController.attach(e)}detach(){this.attachableController.detach()}connectedCallback(){super.connectedCallback(),this.setAttribute("aria-hidden","true")}render(){const e={hovered:this.hovered,pressed:this.pressed};return x`<div class="surface ${J(e)}"></div>`}update(e){e.has("disabled")&&this.disabled&&(this.hovered=!1,this.pressed=!1),super.update(e)}handlePointerenter(e){this.shouldReactToEvent(e)&&(this.hovered=!0)}handlePointerleave(e){this.shouldReactToEvent(e)&&(this.hovered=!1,this.state!==W.INACTIVE&&this.endPressAnimation())}handlePointerup(e){if(this.shouldReactToEvent(e)){if(this.state===W.HOLDING){this.state=W.WAITING_FOR_CLICK;return}if(this.state===W.TOUCH_DELAY){this.state=W.WAITING_FOR_CLICK,this.startPressAnimation(this.rippleStartEvent);return}}}async handlePointerdown(e){if(this.shouldReactToEvent(e)){if(this.rippleStartEvent=e,!this.isTouch(e)){this.state=W.WAITING_FOR_CLICK,this.startPressAnimation(e);return}this.state=W.TOUCH_DELAY,await new Promise(t=>{setTimeout(t,Xn)}),this.state===W.TOUCH_DELAY&&(this.state=W.HOLDING,this.startPressAnimation(e))}}handleClick(){if(!this.disabled){if(this.state===W.WAITING_FOR_CLICK){this.endPressAnimation();return}this.state===W.INACTIVE&&(this.startPressAnimation(),this.endPressAnimation())}}handlePointercancel(e){this.shouldReactToEvent(e)&&this.endPressAnimation()}handleContextmenu(){this.disabled||this.endPressAnimation()}determineRippleSize(){const{height:e,width:t}=this.getBoundingClientRect(),r=Math.max(e,t),i=Math.max(jn*r,Wn),n=this.currentCSSZoom??1,a=Math.floor(r*Un/n),l=Math.sqrt(t**2+e**2)+Vn;this.initialSize=a;const u=(l+i)/a;this.rippleScale=`${u/n}`,this.rippleSize=`${a}px`}getNormalizedPointerEventCoords(e){const{scrollX:t,scrollY:r}=window,{left:i,top:n}=this.getBoundingClientRect(),a=t+i,s=r+n,{pageX:l,pageY:u}=e,d=this.currentCSSZoom??1;return{x:(l-a)/d,y:(u-s)/d}}getTranslationCoordinates(e){const{height:t,width:r}=this.getBoundingClientRect(),i=this.currentCSSZoom??1,n={x:(r/i-this.initialSize)/2,y:(t/i-this.initialSize)/2};let a;return e instanceof PointerEvent?a=this.getNormalizedPointerEventCoords(e):a={x:r/i/2,y:t/i/2},a={x:a.x-this.initialSize/2,y:a.y-this.initialSize/2},{startPoint:a,endPoint:n}}startPressAnimation(e){if(!this.mdRoot)return;this.pressed=!0,this.growAnimation?.cancel(),this.determineRippleSize();const{startPoint:t,endPoint:r}=this.getTranslationCoordinates(e),i=`${t.x}px, ${t.y}px`,n=`${r.x}px, ${r.y}px`;this.growAnimation=this.mdRoot.animate({top:[0,0],left:[0,0],height:[this.rippleSize,this.rippleSize],width:[this.rippleSize,this.rippleSize],transform:[`translate(${i}) scale(1)`,`translate(${n}) scale(${this.rippleScale})`]},{pseudoElement:Kn,duration:Hn,easing:ae.STANDARD,fill:Yn})}async endPressAnimation(){this.rippleStartEvent=void 0,this.state=W.INACTIVE;const e=this.growAnimation;let t=1/0;if(typeof e?.currentTime=="number"?t=e.currentTime:e?.currentTime&&(t=e.currentTime.to("ms").value),t>=Ho){this.pressed=!1;return}await new Promise(r=>{setTimeout(r,Ho-t)}),this.growAnimation===e&&(this.pressed=!1)}shouldReactToEvent(e){if(this.disabled||!e.isPrimary||this.rippleStartEvent&&this.rippleStartEvent.pointerId!==e.pointerId)return!1;if(e.type==="pointerenter"||e.type==="pointerleave")return!this.isTouch(e);const t=e.buttons===1;return this.isTouch(e)||t}isTouch({pointerType:e}){return e==="touch"}async handleEvent(e){if(!Zn?.matches)switch(e.type){case"click":this.handleClick();break;case"contextmenu":this.handleContextmenu();break;case"pointercancel":this.handlePointercancel(e);break;case"pointerdown":await this.handlePointerdown(e);break;case"pointerenter":this.handlePointerenter(e);break;case"pointerleave":this.handlePointerleave(e);break;case"pointerup":this.handlePointerup(e);break}}onControlChange(e,t){for(const r of Gn)e?.removeEventListener(r,this),t?.addEventListener(r,this)}}c([h({type:Boolean,reflect:!0})],at.prototype,"disabled",void 0);c([F()],at.prototype,"hovered",void 0);c([F()],at.prototype,"pressed",void 0);c([L(".surface")],at.prototype,"mdRoot",void 0);const Qn=C`:host{display:flex;margin:auto;pointer-events:none}:host([disabled]){display:none}@media(forced-colors: active){:host{display:none}}:host,.surface{border-radius:inherit;position:absolute;inset:0;overflow:hidden}.surface{-webkit-tap-highlight-color:rgba(0,0,0,0)}.surface::before,.surface::after{content:"";opacity:0;position:absolute}.surface::before{background-color:var(--md-ripple-hover-color, var(--md-sys-color-on-surface, #1d1b20));inset:0;transition:opacity 15ms linear,background-color 15ms linear}.surface::after{background:radial-gradient(closest-side, var(--md-ripple-pressed-color, var(--md-sys-color-on-surface, #1d1b20)) max(100% - 70px, 65%), transparent 100%);transform-origin:center center;transition:opacity 375ms linear}.hovered::before{background-color:var(--md-ripple-hover-color, var(--md-sys-color-on-surface, #1d1b20));opacity:var(--md-ripple-hover-opacity, 0.08)}.pressed::after{opacity:var(--md-ripple-pressed-opacity, 0.12);transition-duration:105ms}
`;let yr=class extends at{};yr.styles=[Qn];yr=c([B("md-ripple")],yr);const ki=["role","ariaAtomic","ariaAutoComplete","ariaBusy","ariaChecked","ariaColCount","ariaColIndex","ariaColSpan","ariaCurrent","ariaDisabled","ariaExpanded","ariaHasPopup","ariaHidden","ariaInvalid","ariaKeyShortcuts","ariaLabel","ariaLevel","ariaLive","ariaModal","ariaMultiLine","ariaMultiSelectable","ariaOrientation","ariaPlaceholder","ariaPosInSet","ariaPressed","ariaReadOnly","ariaRequired","ariaRoleDescription","ariaRowCount","ariaRowIndex","ariaRowSpan","ariaSelected","ariaSetSize","ariaSort","ariaValueMax","ariaValueMin","ariaValueNow","ariaValueText"],Jn=ki.map(Ei);function rr(o){return Jn.includes(o)}function Ei(o){return o.replace("aria","aria-").replace(/Elements?/g,"").toLowerCase()}const pt=Symbol("privateIgnoreAttributeChangesFor");function Ce(o){var e;class t extends o{constructor(){super(...arguments),this[e]=new Set}attributeChangedCallback(i,n,a){if(!rr(i)){super.attributeChangedCallback(i,n,a);return}if(this[pt].has(i))return;this[pt].add(i),this.removeAttribute(i),this[pt].delete(i);const s=_r(i);a===null?delete this.dataset[s]:this.dataset[s]=a,this.requestUpdate(_r(i),n)}getAttribute(i){return rr(i)?super.getAttribute(xr(i)):super.getAttribute(i)}removeAttribute(i){super.removeAttribute(i),rr(i)&&(super.removeAttribute(xr(i)),this.requestUpdate())}}return e=pt,ea(t),t}function ea(o){for(const e of ki){const t=Ei(e),r=xr(t),i=_r(t);o.createProperty(e,{attribute:t,noAccessor:!0}),o.createProperty(Symbol(r),{attribute:r,noAccessor:!0}),Object.defineProperty(o.prototype,e,{configurable:!0,enumerable:!0,get(){return this.dataset[i]??null},set(n){const a=this.dataset[i]??null;n!==a&&(n===null?delete this.dataset[i]:this.dataset[i]=n,this.requestUpdate(e,a))}})}}function xr(o){return`data-${o}`}function _r(o){return o.replace(/-\w/,e=>e[1].toUpperCase())}const H=Symbol("internals"),or=Symbol("privateInternals");function st(o){class e extends o{get[H](){return this[or]||(this[or]=this.attachInternals()),this[or]}}return e}function $i(o){o.addInitializer(e=>{const t=e;t.addEventListener("click",async r=>{const{type:i,[H]:n}=t,{form:a}=n;if(!(!a||i==="button")&&(await new Promise(s=>{setTimeout(s)}),!r.defaultPrevented)){if(i==="reset"){a.reset();return}a.addEventListener("submit",s=>{Object.defineProperty(s,"submitter",{configurable:!0,enumerable:!0,get:()=>t})},{capture:!0,once:!0}),n.setFormValue(t.value),a.requestSubmit()}})})}function Ai(o){const e=new MouseEvent("click",{bubbles:!0});return o.dispatchEvent(e),e}function ao(o){return o.currentTarget!==o.target||o.composedPath()[0]!==o.target||o.target.disabled?!1:!ta(o)}function ta(o){const e=wr;return e&&(o.preventDefault(),o.stopImmediatePropagation()),ra(),e}let wr=!1;async function ra(){wr=!0,await null,wr=!1}const oa=Ce(st(S));class U extends oa{get name(){return this.getAttribute("name")??""}set name(e){this.setAttribute("name",e)}get form(){return this[H].form}constructor(){super(),this.disabled=!1,this.softDisabled=!1,this.href="",this.download="",this.target="",this.trailingIcon=!1,this.hasIcon=!1,this.type="submit",this.value="",this.addEventListener("click",this.handleClick.bind(this))}focus(){this.buttonElement?.focus()}blur(){this.buttonElement?.blur()}render(){const e=this.disabled||this.softDisabled,t=this.href?this.renderLink():this.renderButton(),r=this.href?"link":"button";return x`
      ${this.renderElevationOrOutline?.()}
      <div class="background"></div>
      <md-focus-ring part="focus-ring" for=${r}></md-focus-ring>
      <md-ripple
        part="ripple"
        for=${r}
        ?disabled="${e}"></md-ripple>
      ${t}
    `}renderButton(){const{ariaLabel:e,ariaHasPopup:t,ariaExpanded:r}=this;return x`<button
      id="button"
      class="button"
      ?disabled=${this.disabled}
      aria-disabled=${this.softDisabled||f}
      aria-label="${e||f}"
      aria-haspopup="${t||f}"
      aria-expanded="${r||f}">
      ${this.renderContent()}
    </button>`}renderLink(){const{ariaLabel:e,ariaHasPopup:t,ariaExpanded:r}=this;return x`<a
      id="link"
      class="button"
      aria-label="${e||f}"
      aria-haspopup="${t||f}"
      aria-expanded="${r||f}"
      aria-disabled=${this.disabled||this.softDisabled||f}
      tabindex="${this.disabled&&!this.softDisabled?-1:f}"
      href=${this.href}
      download=${this.download||f}
      target=${this.target||f}
      >${this.renderContent()}
    </a>`}renderContent(){const e=x`<slot
      name="icon"
      @slotchange="${this.handleSlotChange}"></slot>`;return x`
      <span class="touch"></span>
      ${this.trailingIcon?f:e}
      <span class="label"><slot></slot></span>
      ${this.trailingIcon?e:f}
    `}handleClick(e){if(this.softDisabled||this.disabled&&this.href){e.stopImmediatePropagation(),e.preventDefault();return}!ao(e)||!this.buttonElement||(this.focus(),Ai(this.buttonElement))}handleSlotChange(){this.hasIcon=this.assignedIcons.length>0}}$i(U);U.formAssociated=!0;U.shadowRootOptions={mode:"open",delegatesFocus:!0};c([h({type:Boolean,reflect:!0})],U.prototype,"disabled",void 0);c([h({type:Boolean,attribute:"soft-disabled",reflect:!0})],U.prototype,"softDisabled",void 0);c([h()],U.prototype,"href",void 0);c([h()],U.prototype,"download",void 0);c([h()],U.prototype,"target",void 0);c([h({type:Boolean,attribute:"trailing-icon",reflect:!0})],U.prototype,"trailingIcon",void 0);c([h({type:Boolean,attribute:"has-icon",reflect:!0})],U.prototype,"hasIcon",void 0);c([h()],U.prototype,"type",void 0);c([h({reflect:!0})],U.prototype,"value",void 0);c([L(".button")],U.prototype,"buttonElement",void 0);c([fe({slot:"icon",flatten:!0})],U.prototype,"assignedIcons",void 0);class ia extends U{renderElevationOrOutline(){return x`<md-elevation part="elevation"></md-elevation>`}}const na=C`:host{--_container-color: var(--md-filled-button-container-color, var(--md-sys-color-primary, #6750a4));--_container-elevation: var(--md-filled-button-container-elevation, 0);--_container-height: var(--md-filled-button-container-height, 40px);--_container-shadow-color: var(--md-filled-button-container-shadow-color, var(--md-sys-color-shadow, #000));--_disabled-container-color: var(--md-filled-button-disabled-container-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-container-elevation: var(--md-filled-button-disabled-container-elevation, 0);--_disabled-container-opacity: var(--md-filled-button-disabled-container-opacity, 0.12);--_disabled-label-text-color: var(--md-filled-button-disabled-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-label-text-opacity: var(--md-filled-button-disabled-label-text-opacity, 0.38);--_focus-container-elevation: var(--md-filled-button-focus-container-elevation, 0);--_focus-label-text-color: var(--md-filled-button-focus-label-text-color, var(--md-sys-color-on-primary, #fff));--_hover-container-elevation: var(--md-filled-button-hover-container-elevation, 1);--_hover-label-text-color: var(--md-filled-button-hover-label-text-color, var(--md-sys-color-on-primary, #fff));--_hover-state-layer-color: var(--md-filled-button-hover-state-layer-color, var(--md-sys-color-on-primary, #fff));--_hover-state-layer-opacity: var(--md-filled-button-hover-state-layer-opacity, 0.08);--_label-text-color: var(--md-filled-button-label-text-color, var(--md-sys-color-on-primary, #fff));--_label-text-font: var(--md-filled-button-label-text-font, var(--md-sys-typescale-label-large-font, var(--md-ref-typeface-plain, Roboto)));--_label-text-line-height: var(--md-filled-button-label-text-line-height, var(--md-sys-typescale-label-large-line-height, 1.25rem));--_label-text-size: var(--md-filled-button-label-text-size, var(--md-sys-typescale-label-large-size, 0.875rem));--_label-text-weight: var(--md-filled-button-label-text-weight, var(--md-sys-typescale-label-large-weight, var(--md-ref-typeface-weight-medium, 500)));--_pressed-container-elevation: var(--md-filled-button-pressed-container-elevation, 0);--_pressed-label-text-color: var(--md-filled-button-pressed-label-text-color, var(--md-sys-color-on-primary, #fff));--_pressed-state-layer-color: var(--md-filled-button-pressed-state-layer-color, var(--md-sys-color-on-primary, #fff));--_pressed-state-layer-opacity: var(--md-filled-button-pressed-state-layer-opacity, 0.12);--_disabled-icon-color: var(--md-filled-button-disabled-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-icon-opacity: var(--md-filled-button-disabled-icon-opacity, 0.38);--_focus-icon-color: var(--md-filled-button-focus-icon-color, var(--md-sys-color-on-primary, #fff));--_hover-icon-color: var(--md-filled-button-hover-icon-color, var(--md-sys-color-on-primary, #fff));--_icon-color: var(--md-filled-button-icon-color, var(--md-sys-color-on-primary, #fff));--_icon-size: var(--md-filled-button-icon-size, 18px);--_pressed-icon-color: var(--md-filled-button-pressed-icon-color, var(--md-sys-color-on-primary, #fff));--_container-shape-start-start: var(--md-filled-button-container-shape-start-start, var(--md-filled-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-start-end: var(--md-filled-button-container-shape-start-end, var(--md-filled-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-end: var(--md-filled-button-container-shape-end-end, var(--md-filled-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-start: var(--md-filled-button-container-shape-end-start, var(--md-filled-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_leading-space: var(--md-filled-button-leading-space, 24px);--_trailing-space: var(--md-filled-button-trailing-space, 24px);--_with-leading-icon-leading-space: var(--md-filled-button-with-leading-icon-leading-space, 16px);--_with-leading-icon-trailing-space: var(--md-filled-button-with-leading-icon-trailing-space, 24px);--_with-trailing-icon-leading-space: var(--md-filled-button-with-trailing-icon-leading-space, 24px);--_with-trailing-icon-trailing-space: var(--md-filled-button-with-trailing-icon-trailing-space, 16px)}
`;const aa=C`md-elevation{transition-duration:280ms}:host(:is([disabled],[soft-disabled])) md-elevation{transition:none}md-elevation{--md-elevation-level: var(--_container-elevation);--md-elevation-shadow-color: var(--_container-shadow-color)}:host(:focus-within) md-elevation{--md-elevation-level: var(--_focus-container-elevation)}:host(:hover) md-elevation{--md-elevation-level: var(--_hover-container-elevation)}:host(:active) md-elevation{--md-elevation-level: var(--_pressed-container-elevation)}:host(:is([disabled],[soft-disabled])) md-elevation{--md-elevation-level: var(--_disabled-container-elevation)}
`;const so=C`:host{border-start-start-radius:var(--_container-shape-start-start);border-start-end-radius:var(--_container-shape-start-end);border-end-start-radius:var(--_container-shape-end-start);border-end-end-radius:var(--_container-shape-end-end);box-sizing:border-box;cursor:pointer;display:inline-flex;gap:8px;min-height:var(--_container-height);outline:none;padding-block:calc((var(--_container-height) - max(var(--_label-text-line-height),var(--_icon-size)))/2);padding-inline-start:var(--_leading-space);padding-inline-end:var(--_trailing-space);place-content:center;place-items:center;position:relative;font-family:var(--_label-text-font);font-size:var(--_label-text-size);line-height:var(--_label-text-line-height);font-weight:var(--_label-text-weight);text-overflow:ellipsis;text-wrap:nowrap;user-select:none;-webkit-tap-highlight-color:rgba(0,0,0,0);vertical-align:top;--md-ripple-hover-color: var(--_hover-state-layer-color);--md-ripple-pressed-color: var(--_pressed-state-layer-color);--md-ripple-hover-opacity: var(--_hover-state-layer-opacity);--md-ripple-pressed-opacity: var(--_pressed-state-layer-opacity)}md-focus-ring{--md-focus-ring-shape-start-start: var(--_container-shape-start-start);--md-focus-ring-shape-start-end: var(--_container-shape-start-end);--md-focus-ring-shape-end-end: var(--_container-shape-end-end);--md-focus-ring-shape-end-start: var(--_container-shape-end-start)}:host(:is([disabled],[soft-disabled])){cursor:default;pointer-events:none}.button{border-radius:inherit;cursor:inherit;display:inline-flex;align-items:center;justify-content:center;border:none;outline:none;-webkit-appearance:none;vertical-align:middle;background:rgba(0,0,0,0);text-decoration:none;min-width:calc(64px - var(--_leading-space) - var(--_trailing-space));width:100%;z-index:0;height:100%;font:inherit;color:var(--_label-text-color);padding:0;gap:inherit;text-transform:inherit}.button::-moz-focus-inner{padding:0;border:0}:host(:hover) .button{color:var(--_hover-label-text-color)}:host(:focus-within) .button{color:var(--_focus-label-text-color)}:host(:active) .button{color:var(--_pressed-label-text-color)}.background{background:var(--_container-color);border-radius:inherit;inset:0;position:absolute}.label{overflow:hidden}:is(.button,.label,.label slot),.label ::slotted(*){text-overflow:inherit}:host(:is([disabled],[soft-disabled])) .label{color:var(--_disabled-label-text-color);opacity:var(--_disabled-label-text-opacity)}:host(:is([disabled],[soft-disabled])) .background{background:var(--_disabled-container-color);opacity:var(--_disabled-container-opacity)}@media(forced-colors: active){.background{border:1px solid CanvasText}:host(:is([disabled],[soft-disabled])){--_disabled-icon-color: GrayText;--_disabled-icon-opacity: 1;--_disabled-container-opacity: 1;--_disabled-label-text-color: GrayText;--_disabled-label-text-opacity: 1}}:host([has-icon]:not([trailing-icon])){padding-inline-start:var(--_with-leading-icon-leading-space);padding-inline-end:var(--_with-leading-icon-trailing-space)}:host([has-icon][trailing-icon]){padding-inline-start:var(--_with-trailing-icon-leading-space);padding-inline-end:var(--_with-trailing-icon-trailing-space)}::slotted([slot=icon]){display:inline-flex;position:relative;writing-mode:horizontal-tb;fill:currentColor;flex-shrink:0;color:var(--_icon-color);font-size:var(--_icon-size);inline-size:var(--_icon-size);block-size:var(--_icon-size)}:host(:hover) ::slotted([slot=icon]){color:var(--_hover-icon-color)}:host(:focus-within) ::slotted([slot=icon]){color:var(--_focus-icon-color)}:host(:active) ::slotted([slot=icon]){color:var(--_pressed-icon-color)}:host(:is([disabled],[soft-disabled])) ::slotted([slot=icon]){color:var(--_disabled-icon-color);opacity:var(--_disabled-icon-opacity)}.touch{position:absolute;top:50%;height:48px;left:0;right:0;transform:translateY(-50%)}:host([touch-target=wrapper]){margin:max(0px,(48px - var(--_container-height))/2) 0}:host([touch-target=none]) .touch{display:none}
`;let kr=class extends ia{};kr.styles=[so,aa,na];kr=c([B("md-filled-button")],kr);class sa extends U{renderElevationOrOutline(){return x`<div class="outline"></div>`}}const la=C`:host{--_container-height: var(--md-outlined-button-container-height, 40px);--_disabled-label-text-color: var(--md-outlined-button-disabled-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-label-text-opacity: var(--md-outlined-button-disabled-label-text-opacity, 0.38);--_disabled-outline-color: var(--md-outlined-button-disabled-outline-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-outline-opacity: var(--md-outlined-button-disabled-outline-opacity, 0.12);--_focus-label-text-color: var(--md-outlined-button-focus-label-text-color, var(--md-sys-color-primary, #6750a4));--_hover-label-text-color: var(--md-outlined-button-hover-label-text-color, var(--md-sys-color-primary, #6750a4));--_hover-state-layer-color: var(--md-outlined-button-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--_hover-state-layer-opacity: var(--md-outlined-button-hover-state-layer-opacity, 0.08);--_label-text-color: var(--md-outlined-button-label-text-color, var(--md-sys-color-primary, #6750a4));--_label-text-font: var(--md-outlined-button-label-text-font, var(--md-sys-typescale-label-large-font, var(--md-ref-typeface-plain, Roboto)));--_label-text-line-height: var(--md-outlined-button-label-text-line-height, var(--md-sys-typescale-label-large-line-height, 1.25rem));--_label-text-size: var(--md-outlined-button-label-text-size, var(--md-sys-typescale-label-large-size, 0.875rem));--_label-text-weight: var(--md-outlined-button-label-text-weight, var(--md-sys-typescale-label-large-weight, var(--md-ref-typeface-weight-medium, 500)));--_outline-color: var(--md-outlined-button-outline-color, var(--md-sys-color-outline, #79747e));--_outline-width: var(--md-outlined-button-outline-width, 1px);--_pressed-label-text-color: var(--md-outlined-button-pressed-label-text-color, var(--md-sys-color-primary, #6750a4));--_pressed-outline-color: var(--md-outlined-button-pressed-outline-color, var(--md-sys-color-outline, #79747e));--_pressed-state-layer-color: var(--md-outlined-button-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--_pressed-state-layer-opacity: var(--md-outlined-button-pressed-state-layer-opacity, 0.12);--_disabled-icon-color: var(--md-outlined-button-disabled-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-icon-opacity: var(--md-outlined-button-disabled-icon-opacity, 0.38);--_focus-icon-color: var(--md-outlined-button-focus-icon-color, var(--md-sys-color-primary, #6750a4));--_hover-icon-color: var(--md-outlined-button-hover-icon-color, var(--md-sys-color-primary, #6750a4));--_icon-color: var(--md-outlined-button-icon-color, var(--md-sys-color-primary, #6750a4));--_icon-size: var(--md-outlined-button-icon-size, 18px);--_pressed-icon-color: var(--md-outlined-button-pressed-icon-color, var(--md-sys-color-primary, #6750a4));--_container-shape-start-start: var(--md-outlined-button-container-shape-start-start, var(--md-outlined-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-start-end: var(--md-outlined-button-container-shape-start-end, var(--md-outlined-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-end: var(--md-outlined-button-container-shape-end-end, var(--md-outlined-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-start: var(--md-outlined-button-container-shape-end-start, var(--md-outlined-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_leading-space: var(--md-outlined-button-leading-space, 24px);--_trailing-space: var(--md-outlined-button-trailing-space, 24px);--_with-leading-icon-leading-space: var(--md-outlined-button-with-leading-icon-leading-space, 16px);--_with-leading-icon-trailing-space: var(--md-outlined-button-with-leading-icon-trailing-space, 24px);--_with-trailing-icon-leading-space: var(--md-outlined-button-with-trailing-icon-leading-space, 24px);--_with-trailing-icon-trailing-space: var(--md-outlined-button-with-trailing-icon-trailing-space, 16px);--_container-color: none;--_disabled-container-color: none;--_disabled-container-opacity: 0}.outline{inset:0;border-style:solid;position:absolute;box-sizing:border-box;border-color:var(--_outline-color);border-start-start-radius:var(--_container-shape-start-start);border-start-end-radius:var(--_container-shape-start-end);border-end-start-radius:var(--_container-shape-end-start);border-end-end-radius:var(--_container-shape-end-end)}:host(:active) .outline{border-color:var(--_pressed-outline-color)}:host(:is([disabled],[soft-disabled])) .outline{border-color:var(--_disabled-outline-color);opacity:var(--_disabled-outline-opacity)}@media(forced-colors: active){:host(:is([disabled],[soft-disabled])) .background{border-color:GrayText}:host(:is([disabled],[soft-disabled])) .outline{opacity:1}}.outline,md-ripple{border-width:var(--_outline-width)}md-ripple{inline-size:calc(100% - 2*var(--_outline-width));block-size:calc(100% - 2*var(--_outline-width));border-style:solid;border-color:rgba(0,0,0,0)}
`;let Er=class extends sa{};Er.styles=[so,la];Er=c([B("md-outlined-button")],Er);class ca extends U{}const da=C`:host{--_container-height: var(--md-text-button-container-height, 40px);--_disabled-label-text-color: var(--md-text-button-disabled-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-label-text-opacity: var(--md-text-button-disabled-label-text-opacity, 0.38);--_focus-label-text-color: var(--md-text-button-focus-label-text-color, var(--md-sys-color-primary, #6750a4));--_hover-label-text-color: var(--md-text-button-hover-label-text-color, var(--md-sys-color-primary, #6750a4));--_hover-state-layer-color: var(--md-text-button-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--_hover-state-layer-opacity: var(--md-text-button-hover-state-layer-opacity, 0.08);--_label-text-color: var(--md-text-button-label-text-color, var(--md-sys-color-primary, #6750a4));--_label-text-font: var(--md-text-button-label-text-font, var(--md-sys-typescale-label-large-font, var(--md-ref-typeface-plain, Roboto)));--_label-text-line-height: var(--md-text-button-label-text-line-height, var(--md-sys-typescale-label-large-line-height, 1.25rem));--_label-text-size: var(--md-text-button-label-text-size, var(--md-sys-typescale-label-large-size, 0.875rem));--_label-text-weight: var(--md-text-button-label-text-weight, var(--md-sys-typescale-label-large-weight, var(--md-ref-typeface-weight-medium, 500)));--_pressed-label-text-color: var(--md-text-button-pressed-label-text-color, var(--md-sys-color-primary, #6750a4));--_pressed-state-layer-color: var(--md-text-button-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--_pressed-state-layer-opacity: var(--md-text-button-pressed-state-layer-opacity, 0.12);--_disabled-icon-color: var(--md-text-button-disabled-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-icon-opacity: var(--md-text-button-disabled-icon-opacity, 0.38);--_focus-icon-color: var(--md-text-button-focus-icon-color, var(--md-sys-color-primary, #6750a4));--_hover-icon-color: var(--md-text-button-hover-icon-color, var(--md-sys-color-primary, #6750a4));--_icon-color: var(--md-text-button-icon-color, var(--md-sys-color-primary, #6750a4));--_icon-size: var(--md-text-button-icon-size, 18px);--_pressed-icon-color: var(--md-text-button-pressed-icon-color, var(--md-sys-color-primary, #6750a4));--_container-shape-start-start: var(--md-text-button-container-shape-start-start, var(--md-text-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-start-end: var(--md-text-button-container-shape-start-end, var(--md-text-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-end: var(--md-text-button-container-shape-end-end, var(--md-text-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-start: var(--md-text-button-container-shape-end-start, var(--md-text-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_leading-space: var(--md-text-button-leading-space, 12px);--_trailing-space: var(--md-text-button-trailing-space, 12px);--_with-leading-icon-leading-space: var(--md-text-button-with-leading-icon-leading-space, 12px);--_with-leading-icon-trailing-space: var(--md-text-button-with-leading-icon-trailing-space, 16px);--_with-trailing-icon-leading-space: var(--md-text-button-with-trailing-icon-leading-space, 16px);--_with-trailing-icon-trailing-space: var(--md-text-button-with-trailing-icon-trailing-space, 12px);--_container-color: none;--_disabled-container-color: none;--_disabled-container-opacity: 0}
`;let $r=class extends ca{};$r.styles=[so,da];$r=c([B("md-text-button")],$r);function lo(o,e){e.bubbles&&(!o.shadowRoot||e.composed)&&e.stopPropagation();const t=Reflect.construct(e.constructor,[e.type,e]),r=o.dispatchEvent(t);return r||e.preventDefault(),r}const rt=Symbol("createValidator"),ot=Symbol("getValidityAnchor"),ir=Symbol("privateValidator"),he=Symbol("privateSyncValidity"),mt=Symbol("privateCustomValidationMessage");function co(o){var e;class t extends o{constructor(){super(...arguments),this[e]=""}get validity(){return this[he](),this[H].validity}get validationMessage(){return this[he](),this[H].validationMessage}get willValidate(){return this[he](),this[H].willValidate}checkValidity(){return this[he](),this[H].checkValidity()}reportValidity(){return this[he](),this[H].reportValidity()}setCustomValidity(i){this[mt]=i,this[he]()}requestUpdate(i,n,a){super.requestUpdate(i,n,a),this[he]()}firstUpdated(i){super.firstUpdated(i),this[he]()}[(e=mt,he)](){this[ir]||(this[ir]=this[rt]());const{validity:i,validationMessage:n}=this[ir].getValidity(),a=!!this[mt],s=this[mt]||n;this[H].setValidity({...i,customError:a},s,this[ot]()??void 0)}[rt](){throw new Error("Implement [createValidator]")}[ot](){throw new Error("Implement [getValidityAnchor]")}}return t}const ze=Symbol("getFormValue"),Ot=Symbol("getFormState");function uo(o){class e extends o{get form(){return this[H].form}get labels(){return this[H].labels}get name(){return this.getAttribute("name")??""}set name(r){this.setAttribute("name",r)}get disabled(){return this.hasAttribute("disabled")}set disabled(r){this.toggleAttribute("disabled",r)}attributeChangedCallback(r,i,n){if(r==="name"||r==="disabled"){const a=r==="disabled"?i!==null:i;this.requestUpdate(r,a);return}super.attributeChangedCallback(r,i,n)}requestUpdate(r,i,n){super.requestUpdate(r,i,n),this[H].setFormValue(this[ze](),this[Ot]())}[ze](){throw new Error("Implement [getFormValue]")}[Ot](){return this[ze]()}formDisabledCallback(r){this.disabled=r}}return e.formAssociated=!0,c([h({noAccessor:!0})],e.prototype,"name",null),c([h({type:Boolean,noAccessor:!0})],e.prototype,"disabled",null),e}class ho{constructor(e){this.getCurrentState=e,this.currentValidity={validity:{},validationMessage:""}}getValidity(){const e=this.getCurrentState();if(!(!this.prevState||!this.equals(this.prevState,e)))return this.currentValidity;const{validity:r,validationMessage:i}=this.computeValidity(e);return this.prevState=this.copy(e),this.currentValidity={validationMessage:i,validity:{badInput:r.badInput,customError:r.customError,patternMismatch:r.patternMismatch,rangeOverflow:r.rangeOverflow,rangeUnderflow:r.rangeUnderflow,stepMismatch:r.stepMismatch,tooLong:r.tooLong,tooShort:r.tooShort,typeMismatch:r.typeMismatch,valueMissing:r.valueMissing}},this.currentValidity}}class ua extends ho{computeValidity(e){return this.checkboxControl||(this.checkboxControl=document.createElement("input"),this.checkboxControl.type="checkbox"),this.checkboxControl.checked=e.checked,this.checkboxControl.required=e.required,{validity:this.checkboxControl.validity,validationMessage:this.checkboxControl.validationMessage}}equals(e,t){return e.checked===t.checked&&e.required===t.required}copy({checked:e,required:t}){return{checked:e,required:t}}}const ha=Ce(co(uo(st(S))));class ce extends ha{constructor(){super(),this.checked=!1,this.indeterminate=!1,this.required=!1,this.value="on",this.prevChecked=!1,this.prevDisabled=!1,this.prevIndeterminate=!1,this.addEventListener("click",e=>{!ao(e)||!this.input||(this.focus(),Ai(this.input))})}update(e){(e.has("checked")||e.has("disabled")||e.has("indeterminate"))&&(this.prevChecked=e.get("checked")??this.checked,this.prevDisabled=e.get("disabled")??this.disabled,this.prevIndeterminate=e.get("indeterminate")??this.indeterminate),super.update(e)}render(){const e=!this.prevChecked&&!this.prevIndeterminate,t=this.prevChecked&&!this.prevIndeterminate,r=this.prevIndeterminate,i=this.checked&&!this.indeterminate,n=this.indeterminate,a=J({disabled:this.disabled,selected:i||n,unselected:!i&&!n,checked:i,indeterminate:n,"prev-unselected":e,"prev-checked":t,"prev-indeterminate":r,"prev-disabled":this.prevDisabled}),{ariaLabel:s,ariaInvalid:l}=this;return x`
      <div class="container ${a}">
        <input
          type="checkbox"
          id="input"
          aria-checked=${n?"mixed":f}
          aria-label=${s||f}
          aria-invalid=${l||f}
          ?disabled=${this.disabled}
          ?required=${this.required}
          .indeterminate=${this.indeterminate}
          .checked=${this.checked}
          @input=${this.handleInput}
          @change=${this.handleChange} />

        <div class="outline"></div>
        <div class="background"></div>
        <md-focus-ring part="focus-ring" for="input"></md-focus-ring>
        <md-ripple for="input" ?disabled=${this.disabled}></md-ripple>
        <svg class="icon" viewBox="0 0 18 18" aria-hidden="true">
          <rect class="mark short" />
          <rect class="mark long" />
        </svg>
      </div>
    `}handleInput(e){const t=e.target;this.checked=t.checked,this.indeterminate=t.indeterminate}handleChange(e){lo(this,e)}[ze](){return!this.checked||this.indeterminate?null:this.value}[Ot](){return String(this.checked)}formResetCallback(){this.checked=this.hasAttribute("checked")}formStateRestoreCallback(e){this.checked=e==="true"}[rt](){return new ua(()=>this)}[ot](){return this.input}}ce.shadowRootOptions={...S.shadowRootOptions,delegatesFocus:!0};c([h({type:Boolean})],ce.prototype,"checked",void 0);c([h({type:Boolean})],ce.prototype,"indeterminate",void 0);c([h({type:Boolean})],ce.prototype,"required",void 0);c([h()],ce.prototype,"value",void 0);c([F()],ce.prototype,"prevChecked",void 0);c([F()],ce.prototype,"prevDisabled",void 0);c([F()],ce.prototype,"prevIndeterminate",void 0);c([L("input")],ce.prototype,"input",void 0);const pa=C`:host{border-start-start-radius:var(--md-checkbox-container-shape-start-start, var(--md-checkbox-container-shape, 2px));border-start-end-radius:var(--md-checkbox-container-shape-start-end, var(--md-checkbox-container-shape, 2px));border-end-end-radius:var(--md-checkbox-container-shape-end-end, var(--md-checkbox-container-shape, 2px));border-end-start-radius:var(--md-checkbox-container-shape-end-start, var(--md-checkbox-container-shape, 2px));display:inline-flex;height:var(--md-checkbox-container-size, 18px);position:relative;vertical-align:top;width:var(--md-checkbox-container-size, 18px);-webkit-tap-highlight-color:rgba(0,0,0,0);cursor:pointer}:host([disabled]){cursor:default}:host([touch-target=wrapper]){margin:max(0px,(48px - var(--md-checkbox-container-size, 18px))/2)}md-focus-ring{height:44px;inset:unset;width:44px}input{appearance:none;height:48px;margin:0;opacity:0;outline:none;position:absolute;width:48px;z-index:1;cursor:inherit}:host([touch-target=none]) input{height:100%;width:100%}.container{border-radius:inherit;display:flex;height:100%;place-content:center;place-items:center;position:relative;width:100%}.outline,.background,.icon{inset:0;position:absolute}.outline,.background{border-radius:inherit}.outline{border-color:var(--md-checkbox-outline-color, var(--md-sys-color-on-surface-variant, #49454f));border-style:solid;border-width:var(--md-checkbox-outline-width, 2px);box-sizing:border-box}.background{background-color:var(--md-checkbox-selected-container-color, var(--md-sys-color-primary, #6750a4))}.background,.icon{opacity:0;transition-duration:150ms,50ms;transition-property:transform,opacity;transition-timing-function:cubic-bezier(0.3, 0, 0.8, 0.15),linear;transform:scale(0.6)}:where(.selected) :is(.background,.icon){opacity:1;transition-duration:350ms,50ms;transition-timing-function:cubic-bezier(0.05, 0.7, 0.1, 1),linear;transform:scale(1)}md-ripple{border-radius:var(--md-checkbox-state-layer-shape, var(--md-sys-shape-corner-full, 9999px));height:var(--md-checkbox-state-layer-size, 40px);inset:unset;width:var(--md-checkbox-state-layer-size, 40px);--md-ripple-hover-color: var(--md-checkbox-hover-state-layer-color, var(--md-sys-color-on-surface, #1d1b20));--md-ripple-hover-opacity: var(--md-checkbox-hover-state-layer-opacity, 0.08);--md-ripple-pressed-color: var(--md-checkbox-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--md-ripple-pressed-opacity: var(--md-checkbox-pressed-state-layer-opacity, 0.12)}.selected md-ripple{--md-ripple-hover-color: var(--md-checkbox-selected-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--md-ripple-hover-opacity: var(--md-checkbox-selected-hover-state-layer-opacity, 0.08);--md-ripple-pressed-color: var(--md-checkbox-selected-pressed-state-layer-color, var(--md-sys-color-on-surface, #1d1b20));--md-ripple-pressed-opacity: var(--md-checkbox-selected-pressed-state-layer-opacity, 0.12)}.icon{fill:var(--md-checkbox-selected-icon-color, var(--md-sys-color-on-primary, #fff));height:var(--md-checkbox-icon-size, 18px);width:var(--md-checkbox-icon-size, 18px)}.mark.short{height:2px;transition-property:transform,height;width:2px}.mark.long{height:2px;transition-property:transform,width;width:10px}.mark{animation-duration:150ms;animation-timing-function:cubic-bezier(0.3, 0, 0.8, 0.15);transition-duration:150ms;transition-timing-function:cubic-bezier(0.3, 0, 0.8, 0.15)}.selected .mark{animation-duration:350ms;animation-timing-function:cubic-bezier(0.05, 0.7, 0.1, 1);transition-duration:350ms;transition-timing-function:cubic-bezier(0.05, 0.7, 0.1, 1)}.checked .mark,.prev-checked.unselected .mark{transform:scaleY(-1) translate(7px, -14px) rotate(45deg)}.checked .mark.short,.prev-checked.unselected .mark.short{height:5.6568542495px}.checked .mark.long,.prev-checked.unselected .mark.long{width:11.313708499px}.indeterminate .mark,.prev-indeterminate.unselected .mark{transform:scaleY(-1) translate(4px, -10px) rotate(0deg)}.prev-unselected .mark{transition-property:none}.prev-unselected.checked .mark.long{animation-name:prev-unselected-to-checked}@keyframes prev-unselected-to-checked{from{width:0}}:where(:hover) .outline{border-color:var(--md-checkbox-hover-outline-color, var(--md-sys-color-on-surface, #1d1b20));border-width:var(--md-checkbox-hover-outline-width, 2px)}:where(:hover) .background{background:var(--md-checkbox-selected-hover-container-color, var(--md-sys-color-primary, #6750a4))}:where(:hover) .icon{fill:var(--md-checkbox-selected-hover-icon-color, var(--md-sys-color-on-primary, #fff))}:where(:focus-within) .outline{border-color:var(--md-checkbox-focus-outline-color, var(--md-sys-color-on-surface, #1d1b20));border-width:var(--md-checkbox-focus-outline-width, 2px)}:where(:focus-within) .background{background:var(--md-checkbox-selected-focus-container-color, var(--md-sys-color-primary, #6750a4))}:where(:focus-within) .icon{fill:var(--md-checkbox-selected-focus-icon-color, var(--md-sys-color-on-primary, #fff))}:where(:active) .outline{border-color:var(--md-checkbox-pressed-outline-color, var(--md-sys-color-on-surface, #1d1b20));border-width:var(--md-checkbox-pressed-outline-width, 2px)}:where(:active) .background{background:var(--md-checkbox-selected-pressed-container-color, var(--md-sys-color-primary, #6750a4))}:where(:active) .icon{fill:var(--md-checkbox-selected-pressed-icon-color, var(--md-sys-color-on-primary, #fff))}:where(.disabled,.prev-disabled) :is(.background,.icon,.mark){animation-duration:0s;transition-duration:0s}:where(.disabled) .outline{border-color:var(--md-checkbox-disabled-outline-color, var(--md-sys-color-on-surface, #1d1b20));border-width:var(--md-checkbox-disabled-outline-width, 2px);opacity:var(--md-checkbox-disabled-container-opacity, 0.38)}:where(.selected.disabled) .outline{visibility:hidden}:where(.selected.disabled) .background{background:var(--md-checkbox-selected-disabled-container-color, var(--md-sys-color-on-surface, #1d1b20));opacity:var(--md-checkbox-selected-disabled-container-opacity, 0.38)}:where(.disabled) .icon{fill:var(--md-checkbox-selected-disabled-icon-color, var(--md-sys-color-surface, #fef7ff))}@media(forced-colors: active){.background{background-color:CanvasText}.selected.disabled .background{background-color:GrayText;opacity:1}.outline{border-color:CanvasText}.disabled .outline{border-color:GrayText;opacity:1}.icon{fill:Canvas}}
`;let Ar=class extends ce{};Ar.styles=[pa];Ar=c([B("md-checkbox")],Ar);class jt extends S{constructor(){super(...arguments),this.inset=!1,this.insetStart=!1,this.insetEnd=!1}}c([h({type:Boolean,reflect:!0})],jt.prototype,"inset",void 0);c([h({type:Boolean,reflect:!0,attribute:"inset-start"})],jt.prototype,"insetStart",void 0);c([h({type:Boolean,reflect:!0,attribute:"inset-end"})],jt.prototype,"insetEnd",void 0);const ma=C`:host{box-sizing:border-box;color:var(--md-divider-color, var(--md-sys-color-outline-variant, #cac4d0));display:flex;height:var(--md-divider-thickness, 1px);width:100%}:host([inset]),:host([inset-start]){padding-inline-start:16px}:host([inset]),:host([inset-end]){padding-inline-end:16px}:host::before{background:currentColor;content:"";height:100%;width:100%}@media(forced-colors: active){:host::before{background:CanvasText}}
`;let Cr=class extends jt{};Cr.styles=[ma];Cr=c([B("md-divider")],Cr);const fa={dialog:[[[{transform:"translateY(-50px)"},{transform:"translateY(0)"}],{duration:500,easing:ae.EMPHASIZED}]],scrim:[[[{opacity:0},{opacity:.32}],{duration:500,easing:"linear"}]],container:[[[{opacity:0},{opacity:1}],{duration:50,easing:"linear",pseudoElement:"::before"}],[[{height:"35%"},{height:"100%"}],{duration:500,easing:ae.EMPHASIZED,pseudoElement:"::before"}]],headline:[[[{opacity:0},{opacity:0,offset:.2},{opacity:1}],{duration:250,easing:"linear",fill:"forwards"}]],content:[[[{opacity:0},{opacity:0,offset:.2},{opacity:1}],{duration:250,easing:"linear",fill:"forwards"}]],actions:[[[{opacity:0},{opacity:0,offset:.5},{opacity:1}],{duration:300,easing:"linear",fill:"forwards"}]]},va={dialog:[[[{transform:"translateY(0)"},{transform:"translateY(-50px)"}],{duration:150,easing:ae.EMPHASIZED_ACCELERATE}]],scrim:[[[{opacity:.32},{opacity:0}],{duration:150,easing:"linear"}]],container:[[[{height:"100%"},{height:"35%"}],{duration:150,easing:ae.EMPHASIZED_ACCELERATE,pseudoElement:"::before"}],[[{opacity:"1"},{opacity:"0"}],{delay:100,duration:50,easing:"linear",pseudoElement:"::before"}]],headline:[[[{opacity:1},{opacity:0}],{duration:100,easing:"linear",fill:"forwards"}]],content:[[[{opacity:1},{opacity:0}],{duration:100,easing:"linear",fill:"forwards"}]],actions:[[[{opacity:1},{opacity:0}],{duration:100,easing:"linear",fill:"forwards"}]]};const ga=Ce(S);class M extends ga{get open(){return this.isOpen}set open(e){e!==this.isOpen&&(this.isOpen=e,e?(this.setAttribute("open",""),this.show()):(this.removeAttribute("open"),this.close()))}constructor(){super(),this.quick=!1,this.returnValue="",this.noFocusTrap=!1,this.getOpenAnimation=()=>fa,this.getCloseAnimation=()=>va,this.isOpen=!1,this.isOpening=!1,this.isConnectedPromise=this.getIsConnectedPromise(),this.isAtScrollTop=!1,this.isAtScrollBottom=!1,this.nextClickIsFromContent=!1,this.hasHeadline=!1,this.hasActions=!1,this.hasIcon=!1,this.escapePressedWithoutCancel=!1,this.treewalker=document.createTreeWalker(this,NodeFilter.SHOW_ELEMENT),this.addEventListener("submit",this.handleSubmit)}async show(){this.isOpening=!0,await this.isConnectedPromise,await this.updateComplete;const e=this.dialog;if(e.open||!this.isOpening){this.isOpening=!1;return}if(!this.dispatchEvent(new Event("open",{cancelable:!0}))){this.open=!1,this.isOpening=!1;return}e.showModal(),this.open=!0,this.scroller&&(this.scroller.scrollTop=0),this.querySelector("[autofocus]")?.focus(),await this.animateDialog(this.getOpenAnimation()),this.dispatchEvent(new Event("opened")),this.isOpening=!1}async close(e=this.returnValue){if(this.isOpening=!1,!this.isConnected){this.open=!1;return}await this.updateComplete;const t=this.dialog;if(!t.open||this.isOpening){this.open=!1;return}const r=this.returnValue;if(this.returnValue=e,!this.dispatchEvent(new Event("close",{cancelable:!0}))){this.returnValue=r;return}await this.animateDialog(this.getCloseAnimation()),t.close(e),this.open=!1,this.dispatchEvent(new Event("closed"))}connectedCallback(){super.connectedCallback(),this.isConnectedPromiseResolve()}disconnectedCallback(){super.disconnectedCallback(),this.isConnectedPromise=this.getIsConnectedPromise()}render(){const e=this.open&&!(this.isAtScrollTop&&this.isAtScrollBottom),t={"has-headline":this.hasHeadline,"has-actions":this.hasActions,"has-icon":this.hasIcon,scrollable:e,"show-top-divider":e&&!this.isAtScrollTop,"show-bottom-divider":e&&!this.isAtScrollBottom},r=this.open&&!this.noFocusTrap,i=x`
      <div
        class="focus-trap"
        tabindex="0"
        aria-hidden="true"
        @focus=${this.handleFocusTrapFocus}></div>
    `,{ariaLabel:n}=this;return x`
      <div class="scrim"></div>
      <dialog
        class=${J(t)}
        aria-label=${n||f}
        aria-labelledby=${this.hasHeadline?"headline":f}
        role=${this.type==="alert"?"alertdialog":f}
        @cancel=${this.handleCancel}
        @click=${this.handleDialogClick}
        @close=${this.handleClose}
        @keydown=${this.handleKeydown}
        .returnValue=${this.returnValue||f}>
        ${r?i:f}
        <div class="container" @click=${this.handleContentClick}>
          <div class="headline">
            <div class="icon" aria-hidden="true">
              <slot name="icon" @slotchange=${this.handleIconChange}></slot>
            </div>
            <h2 id="headline" aria-hidden=${!this.hasHeadline||f}>
              <slot
                name="headline"
                @slotchange=${this.handleHeadlineChange}></slot>
            </h2>
            <md-divider></md-divider>
          </div>
          <div class="scroller">
            <div class="content">
              <div class="top anchor"></div>
              <slot name="content"></slot>
              <div class="bottom anchor"></div>
            </div>
          </div>
          <div class="actions">
            <md-divider></md-divider>
            <slot name="actions" @slotchange=${this.handleActionsChange}></slot>
          </div>
        </div>
        ${r?i:f}
      </dialog>
    `}firstUpdated(){this.intersectionObserver=new IntersectionObserver(e=>{for(const t of e)this.handleAnchorIntersection(t)},{root:this.scroller}),this.intersectionObserver.observe(this.topAnchor),this.intersectionObserver.observe(this.bottomAnchor)}handleDialogClick(){if(this.nextClickIsFromContent){this.nextClickIsFromContent=!1;return}this.dispatchEvent(new Event("cancel",{cancelable:!0}))&&this.close()}handleContentClick(){this.nextClickIsFromContent=!0}handleSubmit(e){const t=e.target,{submitter:r}=e;t.getAttribute("method")!=="dialog"||!r||this.close(r.getAttribute("value")??this.returnValue)}handleCancel(e){if(e.target!==this.dialog)return;this.escapePressedWithoutCancel=!1;const t=!lo(this,e);e.preventDefault(),!t&&this.close()}handleClose(){this.escapePressedWithoutCancel&&(this.escapePressedWithoutCancel=!1,this.dialog?.dispatchEvent(new Event("cancel",{cancelable:!0})))}handleKeydown(e){e.key==="Escape"&&(this.escapePressedWithoutCancel=!0,setTimeout(()=>{this.escapePressedWithoutCancel=!1}))}async animateDialog(e){if(this.cancelAnimations?.abort(),this.cancelAnimations=new AbortController,this.quick)return;const{dialog:t,scrim:r,container:i,headline:n,content:a,actions:s}=this;if(!t||!r||!i||!n||!a||!s)return;const{container:l,dialog:u,scrim:d,headline:p,content:m,actions:v}=e,g=[[t,u??[]],[r,d??[]],[i,l??[]],[n,p??[]],[a,m??[]],[s,v??[]]],b=[];for(const[A,T]of g)for(const E of T){const z=A.animate(...E);this.cancelAnimations.signal.addEventListener("abort",()=>{z.cancel()}),b.push(z)}await Promise.all(b.map(A=>A.finished.catch(()=>{})))}handleHeadlineChange(e){const t=e.target;this.hasHeadline=t.assignedElements().length>0}handleActionsChange(e){const t=e.target;this.hasActions=t.assignedElements().length>0}handleIconChange(e){const t=e.target;this.hasIcon=t.assignedElements().length>0}handleAnchorIntersection(e){const{target:t,isIntersecting:r}=e;t===this.topAnchor&&(this.isAtScrollTop=r),t===this.bottomAnchor&&(this.isAtScrollBottom=r)}getIsConnectedPromise(){return new Promise(e=>{this.isConnectedPromiseResolve=e})}handleFocusTrapFocus(e){const[t,r]=this.getFirstAndLastFocusableChildren();if(!t||!r){this.dialog?.focus();return}const i=e.target===this.firstFocusTrap,n=!i,a=e.relatedTarget===t,s=e.relatedTarget===r,l=!a&&!s;if(n&&s||i&&l){t.focus();return}if(i&&a||n&&l){r.focus();return}}getFirstAndLastFocusableChildren(){if(!this.treewalker)return[null,null];let e=null,t=null;for(this.treewalker.currentNode=this.treewalker.root;this.treewalker.nextNode();){const r=this.treewalker.currentNode;ba(r)&&(e||(e=r),t=r)}return[e,t]}}c([h({type:Boolean})],M.prototype,"open",null);c([h({type:Boolean})],M.prototype,"quick",void 0);c([h({attribute:!1})],M.prototype,"returnValue",void 0);c([h()],M.prototype,"type",void 0);c([h({type:Boolean,attribute:"no-focus-trap"})],M.prototype,"noFocusTrap",void 0);c([L("dialog")],M.prototype,"dialog",void 0);c([L(".scrim")],M.prototype,"scrim",void 0);c([L(".container")],M.prototype,"container",void 0);c([L(".headline")],M.prototype,"headline",void 0);c([L(".content")],M.prototype,"content",void 0);c([L(".actions")],M.prototype,"actions",void 0);c([F()],M.prototype,"isAtScrollTop",void 0);c([F()],M.prototype,"isAtScrollBottom",void 0);c([L(".scroller")],M.prototype,"scroller",void 0);c([L(".top.anchor")],M.prototype,"topAnchor",void 0);c([L(".bottom.anchor")],M.prototype,"bottomAnchor",void 0);c([L(".focus-trap")],M.prototype,"firstFocusTrap",void 0);c([F()],M.prototype,"hasHeadline",void 0);c([F()],M.prototype,"hasActions",void 0);c([F()],M.prototype,"hasIcon",void 0);function ba(o){const e=":is(button,input,select,textarea,object,:is(a,area)[href],[tabindex],[contenteditable=true])",t=":not(:disabled,[disabled])";return o.matches(e+t+':not([tabindex^="-"])')?!0:!o.localName.includes("-")||!o.matches(t)?!1:o.shadowRoot?.delegatesFocus??!1}const ya=C`:host{border-start-start-radius:var(--md-dialog-container-shape-start-start, var(--md-dialog-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));border-start-end-radius:var(--md-dialog-container-shape-start-end, var(--md-dialog-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));border-end-end-radius:var(--md-dialog-container-shape-end-end, var(--md-dialog-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));border-end-start-radius:var(--md-dialog-container-shape-end-start, var(--md-dialog-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));display:contents;margin:auto;max-height:min(560px,100% - 48px);max-width:min(560px,100% - 48px);min-height:140px;min-width:280px;position:fixed;height:fit-content;width:fit-content}dialog{background:rgba(0,0,0,0);border:none;border-radius:inherit;flex-direction:column;height:inherit;margin:inherit;max-height:inherit;max-width:inherit;min-height:inherit;min-width:inherit;outline:none;overflow:visible;padding:0;width:inherit}dialog[open]{display:flex}::backdrop{background:none}.scrim{background:var(--md-sys-color-scrim, #000);display:none;inset:0;opacity:32%;pointer-events:none;position:fixed;z-index:1}:host([open]) .scrim{display:flex}h2{all:unset;align-self:stretch}.headline{align-items:center;color:var(--md-dialog-headline-color, var(--md-sys-color-on-surface, #1d1b20));display:flex;flex-direction:column;font-family:var(--md-dialog-headline-font, var(--md-sys-typescale-headline-small-font, var(--md-ref-typeface-brand, Roboto)));font-size:var(--md-dialog-headline-size, var(--md-sys-typescale-headline-small-size, 1.5rem));line-height:var(--md-dialog-headline-line-height, var(--md-sys-typescale-headline-small-line-height, 2rem));font-weight:var(--md-dialog-headline-weight, var(--md-sys-typescale-headline-small-weight, var(--md-ref-typeface-weight-regular, 400)));position:relative}slot[name=headline]::slotted(*){align-items:center;align-self:stretch;box-sizing:border-box;display:flex;gap:8px;padding:24px 24px 0}.icon{display:flex}slot[name=icon]::slotted(*){color:var(--md-dialog-icon-color, var(--md-sys-color-secondary, #625b71));fill:currentColor;font-size:var(--md-dialog-icon-size, 24px);margin-top:24px;height:var(--md-dialog-icon-size, 24px);width:var(--md-dialog-icon-size, 24px)}.has-icon slot[name=headline]::slotted(*){justify-content:center;padding-top:16px}.scrollable slot[name=headline]::slotted(*){padding-bottom:16px}.scrollable.has-headline slot[name=content]::slotted(*){padding-top:8px}.container{border-radius:inherit;display:flex;flex-direction:column;flex-grow:1;overflow:hidden;position:relative;transform-origin:top}.container::before{background:var(--md-dialog-container-color, var(--md-sys-color-surface-container-high, #ece6f0));border-radius:inherit;content:"";inset:0;position:absolute}.scroller{display:flex;flex:1;flex-direction:column;overflow:hidden;z-index:1}.scrollable .scroller{overflow-y:scroll}.content{color:var(--md-dialog-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));font-family:var(--md-dialog-supporting-text-font, var(--md-sys-typescale-body-medium-font, var(--md-ref-typeface-plain, Roboto)));font-size:var(--md-dialog-supporting-text-size, var(--md-sys-typescale-body-medium-size, 0.875rem));line-height:var(--md-dialog-supporting-text-line-height, var(--md-sys-typescale-body-medium-line-height, 1.25rem));flex:1;font-weight:var(--md-dialog-supporting-text-weight, var(--md-sys-typescale-body-medium-weight, var(--md-ref-typeface-weight-regular, 400)));height:min-content;position:relative}slot[name=content]::slotted(*){box-sizing:border-box;padding:24px}.anchor{position:absolute}.top.anchor{top:0}.bottom.anchor{bottom:0}.actions{position:relative}slot[name=actions]::slotted(*){box-sizing:border-box;display:flex;gap:8px;justify-content:flex-end;padding:16px 24px 24px}.has-actions slot[name=content]::slotted(*){padding-bottom:8px}md-divider{display:none;position:absolute}.has-headline.show-top-divider .headline md-divider,.has-actions.show-bottom-divider .actions md-divider{display:flex}.headline md-divider{bottom:0}.actions md-divider{top:0}@media(forced-colors: active){dialog{outline:2px solid WindowText}}
`;let Tr=class extends M{};Tr.styles=[ya];Tr=c([B("md-dialog")],Tr);const xa=Ce(S);class lt extends xa{constructor(){super(...arguments),this.size="medium",this.label="",this.lowered=!1}render(){const{ariaLabel:e}=this;return x`
      <button
        class="fab ${J(this.getRenderClasses())}"
        aria-label=${e||f}>
        <md-elevation part="elevation"></md-elevation>
        <md-focus-ring part="focus-ring"></md-focus-ring>
        <md-ripple class="ripple"></md-ripple>
        ${this.renderTouchTarget()} ${this.renderIcon()} ${this.renderLabel()}
      </button>
    `}getRenderClasses(){const e=!!this.label;return{lowered:this.lowered,small:this.size==="small"&&!e,large:this.size==="large"&&!e,extended:e}}renderTouchTarget(){return x`<div class="touch-target"></div>`}renderLabel(){return this.label?x`<span class="label">${this.label}</span>`:""}renderIcon(){const{ariaLabel:e}=this;return x`<span class="icon">
      <slot
        name="icon"
        aria-hidden=${e||this.label?"true":f}>
        <span></span>
      </slot>
    </span>`}}lt.shadowRootOptions={mode:"open",delegatesFocus:!0};c([h({reflect:!0})],lt.prototype,"size",void 0);c([h()],lt.prototype,"label",void 0);c([h({type:Boolean})],lt.prototype,"lowered",void 0);class Ci extends lt{constructor(){super(...arguments),this.variant="surface"}getRenderClasses(){return{...super.getRenderClasses(),primary:this.variant==="primary",secondary:this.variant==="secondary",tertiary:this.variant==="tertiary"}}}c([h()],Ci.prototype,"variant",void 0);const _a=C`:host{--_container-color: var(--md-fab-container-color, var(--md-sys-color-surface-container-high, #ece6f0));--_container-elevation: var(--md-fab-container-elevation, 3);--_container-height: var(--md-fab-container-height, 56px);--_container-shadow-color: var(--md-fab-container-shadow-color, var(--md-sys-color-shadow, #000));--_container-width: var(--md-fab-container-width, 56px);--_focus-container-elevation: var(--md-fab-focus-container-elevation, 3);--_focus-icon-color: var(--md-fab-focus-icon-color, var(--md-sys-color-primary, #6750a4));--_hover-container-elevation: var(--md-fab-hover-container-elevation, 4);--_hover-icon-color: var(--md-fab-hover-icon-color, var(--md-sys-color-primary, #6750a4));--_hover-state-layer-color: var(--md-fab-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--_hover-state-layer-opacity: var(--md-fab-hover-state-layer-opacity, 0.08);--_icon-color: var(--md-fab-icon-color, var(--md-sys-color-primary, #6750a4));--_icon-size: var(--md-fab-icon-size, 24px);--_lowered-container-color: var(--md-fab-lowered-container-color, var(--md-sys-color-surface-container-low, #f7f2fa));--_lowered-container-elevation: var(--md-fab-lowered-container-elevation, 1);--_lowered-focus-container-elevation: var(--md-fab-lowered-focus-container-elevation, 1);--_lowered-hover-container-elevation: var(--md-fab-lowered-hover-container-elevation, 2);--_lowered-pressed-container-elevation: var(--md-fab-lowered-pressed-container-elevation, 1);--_pressed-container-elevation: var(--md-fab-pressed-container-elevation, 3);--_pressed-icon-color: var(--md-fab-pressed-icon-color, var(--md-sys-color-primary, #6750a4));--_pressed-state-layer-color: var(--md-fab-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--_pressed-state-layer-opacity: var(--md-fab-pressed-state-layer-opacity, 0.12);--_focus-label-text-color: var(--md-fab-focus-label-text-color, var(--md-sys-color-primary, #6750a4));--_hover-label-text-color: var(--md-fab-hover-label-text-color, var(--md-sys-color-primary, #6750a4));--_label-text-color: var(--md-fab-label-text-color, var(--md-sys-color-primary, #6750a4));--_label-text-font: var(--md-fab-label-text-font, var(--md-sys-typescale-label-large-font, var(--md-ref-typeface-plain, Roboto)));--_label-text-line-height: var(--md-fab-label-text-line-height, var(--md-sys-typescale-label-large-line-height, 1.25rem));--_label-text-size: var(--md-fab-label-text-size, var(--md-sys-typescale-label-large-size, 0.875rem));--_label-text-weight: var(--md-fab-label-text-weight, var(--md-sys-typescale-label-large-weight, var(--md-ref-typeface-weight-medium, 500)));--_large-container-height: var(--md-fab-large-container-height, 96px);--_large-container-width: var(--md-fab-large-container-width, 96px);--_large-icon-size: var(--md-fab-large-icon-size, 36px);--_pressed-label-text-color: var(--md-fab-pressed-label-text-color, var(--md-sys-color-primary, #6750a4));--_primary-container-color: var(--md-fab-primary-container-color, var(--md-sys-color-primary-container, #eaddff));--_primary-focus-icon-color: var(--md-fab-primary-focus-icon-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-focus-label-text-color: var(--md-fab-primary-focus-label-text-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-hover-icon-color: var(--md-fab-primary-hover-icon-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-hover-label-text-color: var(--md-fab-primary-hover-label-text-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-hover-state-layer-color: var(--md-fab-primary-hover-state-layer-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-icon-color: var(--md-fab-primary-icon-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-label-text-color: var(--md-fab-primary-label-text-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-pressed-icon-color: var(--md-fab-primary-pressed-icon-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-pressed-label-text-color: var(--md-fab-primary-pressed-label-text-color, var(--md-sys-color-on-primary-container, #21005d));--_primary-pressed-state-layer-color: var(--md-fab-primary-pressed-state-layer-color, var(--md-sys-color-on-primary-container, #21005d));--_secondary-container-color: var(--md-fab-secondary-container-color, var(--md-sys-color-secondary-container, #e8def8));--_secondary-focus-icon-color: var(--md-fab-secondary-focus-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-focus-label-text-color: var(--md-fab-secondary-focus-label-text-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-hover-icon-color: var(--md-fab-secondary-hover-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-hover-label-text-color: var(--md-fab-secondary-hover-label-text-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-hover-state-layer-color: var(--md-fab-secondary-hover-state-layer-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-icon-color: var(--md-fab-secondary-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-label-text-color: var(--md-fab-secondary-label-text-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-pressed-icon-color: var(--md-fab-secondary-pressed-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-pressed-label-text-color: var(--md-fab-secondary-pressed-label-text-color, var(--md-sys-color-on-secondary-container, #1d192b));--_secondary-pressed-state-layer-color: var(--md-fab-secondary-pressed-state-layer-color, var(--md-sys-color-on-secondary-container, #1d192b));--_small-container-height: var(--md-fab-small-container-height, 40px);--_small-container-width: var(--md-fab-small-container-width, 40px);--_small-icon-size: var(--md-fab-small-icon-size, 24px);--_tertiary-container-color: var(--md-fab-tertiary-container-color, var(--md-sys-color-tertiary-container, #ffd8e4));--_tertiary-focus-icon-color: var(--md-fab-tertiary-focus-icon-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-focus-label-text-color: var(--md-fab-tertiary-focus-label-text-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-hover-icon-color: var(--md-fab-tertiary-hover-icon-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-hover-label-text-color: var(--md-fab-tertiary-hover-label-text-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-hover-state-layer-color: var(--md-fab-tertiary-hover-state-layer-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-icon-color: var(--md-fab-tertiary-icon-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-label-text-color: var(--md-fab-tertiary-label-text-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-pressed-icon-color: var(--md-fab-tertiary-pressed-icon-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-pressed-label-text-color: var(--md-fab-tertiary-pressed-label-text-color, var(--md-sys-color-on-tertiary-container, #31111d));--_tertiary-pressed-state-layer-color: var(--md-fab-tertiary-pressed-state-layer-color, var(--md-sys-color-on-tertiary-container, #31111d));--_container-shape-start-start: var(--md-fab-container-shape-start-start, var(--md-fab-container-shape, var(--md-sys-shape-corner-large, 16px)));--_container-shape-start-end: var(--md-fab-container-shape-start-end, var(--md-fab-container-shape, var(--md-sys-shape-corner-large, 16px)));--_container-shape-end-end: var(--md-fab-container-shape-end-end, var(--md-fab-container-shape, var(--md-sys-shape-corner-large, 16px)));--_container-shape-end-start: var(--md-fab-container-shape-end-start, var(--md-fab-container-shape, var(--md-sys-shape-corner-large, 16px)));--_large-container-shape-start-start: var(--md-fab-large-container-shape-start-start, var(--md-fab-large-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));--_large-container-shape-start-end: var(--md-fab-large-container-shape-start-end, var(--md-fab-large-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));--_large-container-shape-end-end: var(--md-fab-large-container-shape-end-end, var(--md-fab-large-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));--_large-container-shape-end-start: var(--md-fab-large-container-shape-end-start, var(--md-fab-large-container-shape, var(--md-sys-shape-corner-extra-large, 28px)));--_small-container-shape-start-start: var(--md-fab-small-container-shape-start-start, var(--md-fab-small-container-shape, var(--md-sys-shape-corner-medium, 12px)));--_small-container-shape-start-end: var(--md-fab-small-container-shape-start-end, var(--md-fab-small-container-shape, var(--md-sys-shape-corner-medium, 12px)));--_small-container-shape-end-end: var(--md-fab-small-container-shape-end-end, var(--md-fab-small-container-shape, var(--md-sys-shape-corner-medium, 12px)));--_small-container-shape-end-start: var(--md-fab-small-container-shape-end-start, var(--md-fab-small-container-shape, var(--md-sys-shape-corner-medium, 12px)));cursor:pointer}:host([size=small][touch-target=wrapper]){margin:max(0px,48px - var(--_small-container-height))}.fab .icon ::slotted(*){color:var(--_icon-color)}.fab:focus{color:var(--_focus-icon-color)}.fab:hover{color:var(--_hover-icon-color)}.fab:active{color:var(--_pressed-icon-color)}.fab{cursor:inherit}.fab.primary{background-color:var(--_primary-container-color);--md-ripple-hover-color: var(--_primary-hover-state-layer-color);--md-ripple-pressed-color: var(--_primary-pressed-state-layer-color)}.fab.primary .icon ::slotted(*){color:var(--_primary-icon-color)}.fab.primary:focus{color:var(--_primary-focus-icon-color)}.fab.primary:hover{color:var(--_primary-hover-icon-color)}.fab.primary:active{color:var(--_primary-pressed-icon-color)}.fab.primary .label{color:var(--_primary-label-text-color)}.fab:hover .fab.primary .label{color:var(--_primary-hover-label-text-color)}.fab:focus .fab.primary .label{color:var(--_primary-focus-label-text-color)}.fab:active .fab.primary .label{color:var(--_primary-pressed-label-text-color)}.fab.secondary{background-color:var(--_secondary-container-color);--md-ripple-hover-color: var(--_secondary-hover-state-layer-color);--md-ripple-pressed-color: var(--_secondary-pressed-state-layer-color)}.fab.secondary .icon ::slotted(*){color:var(--_secondary-icon-color)}.fab.secondary:focus{color:var(--_secondary-focus-icon-color)}.fab.secondary:hover{color:var(--_secondary-hover-icon-color)}.fab.secondary:active{color:var(--_secondary-pressed-icon-color)}.fab.secondary .label{color:var(--_secondary-label-text-color)}.fab:hover .fab.secondary .label{color:var(--_secondary-hover-label-text-color)}.fab:focus .fab.secondary .label{color:var(--_secondary-focus-label-text-color)}.fab:active .fab.secondary .label{color:var(--_secondary-pressed-label-text-color)}.fab.tertiary{background-color:var(--_tertiary-container-color);--md-ripple-hover-color: var(--_tertiary-hover-state-layer-color);--md-ripple-pressed-color: var(--_tertiary-pressed-state-layer-color)}.fab.tertiary .icon ::slotted(*){color:var(--_tertiary-icon-color)}.fab.tertiary:focus{color:var(--_tertiary-focus-icon-color)}.fab.tertiary:hover{color:var(--_tertiary-hover-icon-color)}.fab.tertiary:active{color:var(--_tertiary-pressed-icon-color)}.fab.tertiary .label{color:var(--_tertiary-label-text-color)}.fab:hover .fab.tertiary .label{color:var(--_tertiary-hover-label-text-color)}.fab:focus .fab.tertiary .label{color:var(--_tertiary-focus-label-text-color)}.fab:active .fab.tertiary .label{color:var(--_tertiary-pressed-label-text-color)}.fab.extended slot span{padding-inline-start:4px}.fab.small{width:var(--_small-container-width);height:var(--_small-container-height)}.fab.small .icon ::slotted(*){width:var(--_small-icon-size);height:var(--_small-icon-size);font-size:var(--_small-icon-size)}.fab.small,.fab.small .ripple{border-start-start-radius:var(--_small-container-shape-start-start);border-start-end-radius:var(--_small-container-shape-start-end);border-end-start-radius:var(--_small-container-shape-end-start);border-end-end-radius:var(--_small-container-shape-end-end)}.fab.small md-focus-ring{--md-focus-ring-shape-start-start: var(--_small-container-shape-start-start);--md-focus-ring-shape-start-end: var(--_small-container-shape-start-end);--md-focus-ring-shape-end-end: var(--_small-container-shape-end-end);--md-focus-ring-shape-end-start: var(--_small-container-shape-end-start)}
`;const wa=C`@media(forced-colors: active){.fab{border:1px solid ButtonText}.fab.extended{padding-inline-start:15px;padding-inline-end:19px}md-focus-ring{--md-focus-ring-outward-offset: 3px}}
`;const ka=C`:host{--md-ripple-hover-opacity: var(--_hover-state-layer-opacity);--md-ripple-pressed-opacity: var(--_pressed-state-layer-opacity);display:inline-flex;-webkit-tap-highlight-color:rgba(0,0,0,0)}:host([size=medium][touch-target=wrapper]){margin:max(0px,48px - var(--_container-height))}:host([size=large][touch-target=wrapper]){margin:max(0px,48px - var(--_large-container-height))}.fab,.icon,.icon ::slotted(*){display:flex}.fab{align-items:center;justify-content:center;vertical-align:middle;padding:0;position:relative;height:var(--_container-height);transition-property:background-color;border-width:0px;outline:none;z-index:0;text-transform:inherit}.fab.extended{width:inherit;box-sizing:border-box;padding-inline-start:16px;padding-inline-end:20px}.fab:not(.extended){width:var(--_container-width)}.fab.large{width:var(--_large-container-width);height:var(--_large-container-height)}.fab.large .icon ::slotted(*){width:var(--_large-icon-size);height:var(--_large-icon-size);font-size:var(--_large-icon-size)}.fab.large,.fab.large .ripple{border-start-start-radius:var(--_large-container-shape-start-start);border-start-end-radius:var(--_large-container-shape-start-end);border-end-start-radius:var(--_large-container-shape-end-start);border-end-end-radius:var(--_large-container-shape-end-end)}.fab.large md-focus-ring{--md-focus-ring-shape-start-start: var(--_large-container-shape-start-start);--md-focus-ring-shape-start-end: var(--_large-container-shape-start-end);--md-focus-ring-shape-end-end: var(--_large-container-shape-end-end);--md-focus-ring-shape-end-start: var(--_large-container-shape-end-start)}.fab{--md-elevation-level: var(--_container-elevation);--md-elevation-shadow-color: var(--_container-shadow-color)}.fab:focus{--md-elevation-level: var(--_focus-container-elevation)}.fab:hover{--md-elevation-level: var(--_hover-container-elevation)}.fab:active{--md-elevation-level: var(--_pressed-container-elevation)}.fab.lowered{background-color:var(--_lowered-container-color);--md-elevation-level: var(--_lowered-container-elevation)}.fab.lowered:focus{--md-elevation-level: var(--_lowered-focus-container-elevation)}.fab.lowered:hover{--md-elevation-level: var(--_lowered-hover-container-elevation)}.fab.lowered:active{--md-elevation-level: var(--_lowered-pressed-container-elevation)}.fab{background-color:var(--_container-color);--md-ripple-hover-color: var(--_hover-state-layer-color);--md-ripple-pressed-color: var(--_pressed-state-layer-color)}.fab .label{color:var(--_label-text-color)}.fab:hover .fab .label{color:var(--_hover-label-text-color)}.fab:focus .fab .label{color:var(--_focus-label-text-color)}.fab:active .fab .label{color:var(--_pressed-label-text-color)}.label{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-family:var(--_label-text-font);font-size:var(--_label-text-size);line-height:var(--_label-text-line-height);font-weight:var(--_label-text-weight)}.fab.extended .icon ::slotted(*){margin-inline-end:12px}.ripple{overflow:hidden}.ripple,md-elevation{z-index:-1}.touch-target{position:absolute;top:50%;height:48px;left:50%;width:48px;transform:translate(-50%, -50%)}:host([touch-target=none]) .touch-target{display:none}md-elevation,.fab{transition-duration:280ms;transition-timing-function:cubic-bezier(0.2, 0, 0, 1)}.fab,.ripple{border-start-start-radius:var(--_container-shape-start-start);border-start-end-radius:var(--_container-shape-start-end);border-end-start-radius:var(--_container-shape-end-start);border-end-end-radius:var(--_container-shape-end-end)}md-focus-ring{--md-focus-ring-shape-start-start: var(--_container-shape-start-start);--md-focus-ring-shape-start-end: var(--_container-shape-start-end);--md-focus-ring-shape-end-end: var(--_container-shape-end-end);--md-focus-ring-shape-end-start: var(--_container-shape-end-start)}.icon ::slotted(*){width:var(--_icon-size);height:var(--_icon-size);font-size:var(--_icon-size)}
`;let Ir=class extends Ci{};Ir.styles=[ka,_a,wa];Ir=c([B("md-fab")],Ir);const Ea=C`:host{--_container-color: var(--md-filled-icon-button-container-color, var(--md-sys-color-primary, #6750a4));--_container-height: var(--md-filled-icon-button-container-height, 40px);--_container-width: var(--md-filled-icon-button-container-width, 40px);--_disabled-container-color: var(--md-filled-icon-button-disabled-container-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-container-opacity: var(--md-filled-icon-button-disabled-container-opacity, 0.12);--_disabled-icon-color: var(--md-filled-icon-button-disabled-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-icon-opacity: var(--md-filled-icon-button-disabled-icon-opacity, 0.38);--_focus-icon-color: var(--md-filled-icon-button-focus-icon-color, var(--md-sys-color-on-primary, #fff));--_hover-icon-color: var(--md-filled-icon-button-hover-icon-color, var(--md-sys-color-on-primary, #fff));--_hover-state-layer-color: var(--md-filled-icon-button-hover-state-layer-color, var(--md-sys-color-on-primary, #fff));--_hover-state-layer-opacity: var(--md-filled-icon-button-hover-state-layer-opacity, 0.08);--_icon-color: var(--md-filled-icon-button-icon-color, var(--md-sys-color-on-primary, #fff));--_icon-size: var(--md-filled-icon-button-icon-size, 24px);--_pressed-icon-color: var(--md-filled-icon-button-pressed-icon-color, var(--md-sys-color-on-primary, #fff));--_pressed-state-layer-color: var(--md-filled-icon-button-pressed-state-layer-color, var(--md-sys-color-on-primary, #fff));--_pressed-state-layer-opacity: var(--md-filled-icon-button-pressed-state-layer-opacity, 0.12);--_selected-container-color: var(--md-filled-icon-button-selected-container-color, var(--md-sys-color-primary, #6750a4));--_toggle-selected-focus-icon-color: var(--md-filled-icon-button-toggle-selected-focus-icon-color, var(--md-sys-color-on-primary, #fff));--_toggle-selected-hover-icon-color: var(--md-filled-icon-button-toggle-selected-hover-icon-color, var(--md-sys-color-on-primary, #fff));--_toggle-selected-hover-state-layer-color: var(--md-filled-icon-button-toggle-selected-hover-state-layer-color, var(--md-sys-color-on-primary, #fff));--_toggle-selected-icon-color: var(--md-filled-icon-button-toggle-selected-icon-color, var(--md-sys-color-on-primary, #fff));--_toggle-selected-pressed-icon-color: var(--md-filled-icon-button-toggle-selected-pressed-icon-color, var(--md-sys-color-on-primary, #fff));--_toggle-selected-pressed-state-layer-color: var(--md-filled-icon-button-toggle-selected-pressed-state-layer-color, var(--md-sys-color-on-primary, #fff));--_unselected-container-color: var(--md-filled-icon-button-unselected-container-color, var(--md-sys-color-surface-container-highest, #e6e0e9));--_toggle-focus-icon-color: var(--md-filled-icon-button-toggle-focus-icon-color, var(--md-sys-color-primary, #6750a4));--_toggle-hover-icon-color: var(--md-filled-icon-button-toggle-hover-icon-color, var(--md-sys-color-primary, #6750a4));--_toggle-hover-state-layer-color: var(--md-filled-icon-button-toggle-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--_toggle-icon-color: var(--md-filled-icon-button-toggle-icon-color, var(--md-sys-color-primary, #6750a4));--_toggle-pressed-icon-color: var(--md-filled-icon-button-toggle-pressed-icon-color, var(--md-sys-color-primary, #6750a4));--_toggle-pressed-state-layer-color: var(--md-filled-icon-button-toggle-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--_container-shape-start-start: var(--md-filled-icon-button-container-shape-start-start, var(--md-filled-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-start-end: var(--md-filled-icon-button-container-shape-start-end, var(--md-filled-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-end: var(--md-filled-icon-button-container-shape-end-end, var(--md-filled-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-start: var(--md-filled-icon-button-container-shape-end-start, var(--md-filled-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)))}.icon-button{color:var(--_icon-color)}.icon-button:hover{color:var(--_hover-icon-color)}.icon-button:focus{color:var(--_focus-icon-color)}.icon-button:active{color:var(--_pressed-icon-color)}.icon-button:is(:disabled,[aria-disabled=true]){color:var(--_disabled-icon-color)}.icon-button{--md-ripple-hover-color: var(--_hover-state-layer-color);--md-ripple-hover-opacity: var(--_hover-state-layer-opacity);--md-ripple-pressed-color: var(--_pressed-state-layer-color);--md-ripple-pressed-opacity: var(--_pressed-state-layer-opacity)}.icon-button::before{background-color:var(--_container-color);border-radius:inherit;content:"";inset:0;position:absolute;z-index:-1}.icon-button:is(:disabled,[aria-disabled=true])::before{background-color:var(--_disabled-container-color);opacity:var(--_disabled-container-opacity)}.icon-button:is(:disabled,[aria-disabled=true]) .icon{opacity:var(--_disabled-icon-opacity)}.toggle-filled:not(:disabled,[aria-disabled=true]){color:var(--_toggle-icon-color)}.toggle-filled:not(:disabled,[aria-disabled=true]):hover{color:var(--_toggle-hover-icon-color)}.toggle-filled:not(:disabled,[aria-disabled=true]):focus{color:var(--_toggle-focus-icon-color)}.toggle-filled:not(:disabled,[aria-disabled=true]):active{color:var(--_toggle-pressed-icon-color)}.toggle-filled{--md-ripple-hover-color: var(--_toggle-hover-state-layer-color);--md-ripple-pressed-color: var(--_toggle-pressed-state-layer-color)}.toggle-filled:not(:disabled,[aria-disabled=true])::before{background-color:var(--_unselected-container-color)}.selected:not(:disabled,[aria-disabled=true]){color:var(--_toggle-selected-icon-color)}.selected:not(:disabled,[aria-disabled=true]):hover{color:var(--_toggle-selected-hover-icon-color)}.selected:not(:disabled,[aria-disabled=true]):focus{color:var(--_toggle-selected-focus-icon-color)}.selected:not(:disabled,[aria-disabled=true]):active{color:var(--_toggle-selected-pressed-icon-color)}.selected{--md-ripple-hover-color: var(--_toggle-selected-hover-state-layer-color);--md-ripple-pressed-color: var(--_toggle-selected-pressed-state-layer-color)}.selected:not(:disabled,[aria-disabled=true])::before{background-color:var(--_selected-container-color)}
`;const Ti=Symbol.for(""),$a=o=>{if(o?.r===Ti)return o?._$litStatic$},ke=(o,...e)=>({_$litStatic$:e.reduce(((t,r,i)=>t+(n=>{if(n._$litStatic$!==void 0)return n._$litStatic$;throw Error(`Value passed to 'literal' function must be a 'literal' result: ${n}. Use 'unsafeStatic' to pass non-literal values, but
            take care to ensure page security.`)})(r)+o[i+1]),o[0]),r:Ti}),Uo=new Map,Aa=o=>(e,...t)=>{const r=t.length;let i,n;const a=[],s=[];let l,u=0,d=!1;for(;u<r;){for(l=e[u];u<r&&(n=t[u],(i=$a(n))!==void 0);)l+=i+e[++u],d=!0;u!==r&&s.push(n),a.push(l),u++}if(u===r&&a.push(e[r]),d){const p=a.join("$$lit$$");(e=Uo.get(p))===void 0&&(a.raw=a,Uo.set(p,e=a)),t=s}return o(e,...t)},po=Aa(x);function Vo(o,e=!0){return e&&getComputedStyle(o).getPropertyValue("direction").trim()==="rtl"}const Ca=Ce(st(S));class q extends Ca{get name(){return this.getAttribute("name")??""}set name(e){this.setAttribute("name",e)}get form(){return this[H].form}get labels(){return this[H].labels}constructor(){super(),this.disabled=!1,this.softDisabled=!1,this.flipIconInRtl=!1,this.href="",this.download="",this.target="",this.ariaLabelSelected="",this.toggle=!1,this.selected=!1,this.type="submit",this.value="",this.flipIcon=Vo(this,this.flipIconInRtl),this.addEventListener("click",this.handleClick.bind(this))}willUpdate(){this.href&&(this.disabled=!1,this.softDisabled=!1)}render(){const e=this.href?ke`div`:ke`button`,{ariaLabel:t,ariaHasPopup:r,ariaExpanded:i}=this,n=t&&this.ariaLabelSelected,a=this.toggle?this.selected:f;let s=f;return this.href||(s=n&&this.selected?this.ariaLabelSelected:t),po`<${e}
        class="icon-button ${J(this.getRenderClasses())}"
        id="button"
        aria-label="${s||f}"
        aria-haspopup="${!this.href&&r||f}"
        aria-expanded="${!this.href&&i||f}"
        aria-pressed="${a}"
        aria-disabled=${!this.href&&this.softDisabled||f}
        ?disabled="${!this.href&&this.disabled}"
        @click="${this.handleClickOnChild}">
        ${this.renderFocusRing()}
        ${this.renderRipple()}
        ${this.selected?f:this.renderIcon()}
        ${this.selected?this.renderSelectedIcon():f}
        ${this.href?this.renderLink():this.renderTouchTarget()}
  </${e}>`}renderLink(){const{ariaLabel:e}=this;return x`
      <a
        class="link"
        id="link"
        href="${this.href}"
        download="${this.download||f}"
        target="${this.target||f}"
        aria-label="${e||f}">
        ${this.renderTouchTarget()}
      </a>
    `}getRenderClasses(){return{"flip-icon":this.flipIcon,selected:this.toggle&&this.selected}}renderIcon(){return x`<span class="icon"><slot></slot></span>`}renderSelectedIcon(){return x`<span class="icon icon--selected"
      ><slot name="selected"><slot></slot></slot
    ></span>`}renderTouchTarget(){return x`<span class="touch"></span>`}renderFocusRing(){return x`<md-focus-ring
      part="focus-ring"
      for=${this.href?"link":"button"}></md-focus-ring>`}renderRipple(){const e=!this.href&&(this.disabled||this.softDisabled);return x`<md-ripple
      for=${this.href?"link":f}
      ?disabled="${e}"></md-ripple>`}connectedCallback(){this.flipIcon=Vo(this,this.flipIconInRtl),super.connectedCallback()}handleClick(e){if(!this.href&&this.softDisabled){e.stopImmediatePropagation(),e.preventDefault();return}}async handleClickOnChild(e){await 0,!(!this.toggle||this.disabled||this.softDisabled||e.defaultPrevented)&&(this.selected=!this.selected,this.dispatchEvent(new InputEvent("input",{bubbles:!0,composed:!0})),this.dispatchEvent(new Event("change",{bubbles:!0})))}}$i(q);q.formAssociated=!0;q.shadowRootOptions={mode:"open",delegatesFocus:!0};c([h({type:Boolean,reflect:!0})],q.prototype,"disabled",void 0);c([h({type:Boolean,attribute:"soft-disabled",reflect:!0})],q.prototype,"softDisabled",void 0);c([h({type:Boolean,attribute:"flip-icon-in-rtl"})],q.prototype,"flipIconInRtl",void 0);c([h()],q.prototype,"href",void 0);c([h()],q.prototype,"download",void 0);c([h()],q.prototype,"target",void 0);c([h({attribute:"aria-label-selected"})],q.prototype,"ariaLabelSelected",void 0);c([h({type:Boolean})],q.prototype,"toggle",void 0);c([h({type:Boolean,reflect:!0})],q.prototype,"selected",void 0);c([h()],q.prototype,"type",void 0);c([h({reflect:!0})],q.prototype,"value",void 0);c([F()],q.prototype,"flipIcon",void 0);const mo=C`:host{display:inline-flex;outline:none;-webkit-tap-highlight-color:rgba(0,0,0,0);height:var(--_container-height);width:var(--_container-width);justify-content:center}:host([touch-target=wrapper]){margin:max(0px,(48px - var(--_container-height))/2) max(0px,(48px - var(--_container-width))/2)}md-focus-ring{--md-focus-ring-shape-start-start: var(--_container-shape-start-start);--md-focus-ring-shape-start-end: var(--_container-shape-start-end);--md-focus-ring-shape-end-end: var(--_container-shape-end-end);--md-focus-ring-shape-end-start: var(--_container-shape-end-start)}:host(:is([disabled],[soft-disabled])){pointer-events:none}.icon-button{place-items:center;background:none;border:none;box-sizing:border-box;cursor:pointer;display:flex;place-content:center;outline:none;padding:0;position:relative;text-decoration:none;user-select:none;z-index:0;flex:1;border-start-start-radius:var(--_container-shape-start-start);border-start-end-radius:var(--_container-shape-start-end);border-end-start-radius:var(--_container-shape-end-start);border-end-end-radius:var(--_container-shape-end-end)}.icon ::slotted(*){font-size:var(--_icon-size);height:var(--_icon-size);width:var(--_icon-size);font-weight:inherit}md-ripple{z-index:-1;border-start-start-radius:var(--_container-shape-start-start);border-start-end-radius:var(--_container-shape-start-end);border-end-start-radius:var(--_container-shape-end-start);border-end-end-radius:var(--_container-shape-end-end)}.flip-icon .icon{transform:scaleX(-1)}.icon{display:inline-flex}.link{display:grid;height:100%;outline:none;place-items:center;position:absolute;width:100%}.touch{position:absolute;height:max(48px,100%);width:max(48px,100%)}:host([touch-target=none]) .touch{display:none}@media(forced-colors: active){:host(:is([disabled],[soft-disabled])){--_disabled-icon-color: GrayText;--_disabled-icon-opacity: 1}}
`;let Sr=class extends q{getRenderClasses(){return{...super.getRenderClasses(),filled:!0,"toggle-filled":this.toggle}}};Sr.styles=[mo,Ea];Sr=c([B("md-filled-icon-button")],Sr);const Ta=C`:host{--_container-color: var(--md-filled-tonal-icon-button-container-color, var(--md-sys-color-secondary-container, #e8def8));--_container-height: var(--md-filled-tonal-icon-button-container-height, 40px);--_container-width: var(--md-filled-tonal-icon-button-container-width, 40px);--_disabled-container-color: var(--md-filled-tonal-icon-button-disabled-container-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-container-opacity: var(--md-filled-tonal-icon-button-disabled-container-opacity, 0.12);--_disabled-icon-color: var(--md-filled-tonal-icon-button-disabled-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-icon-opacity: var(--md-filled-tonal-icon-button-disabled-icon-opacity, 0.38);--_focus-icon-color: var(--md-filled-tonal-icon-button-focus-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_hover-icon-color: var(--md-filled-tonal-icon-button-hover-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_hover-state-layer-color: var(--md-filled-tonal-icon-button-hover-state-layer-color, var(--md-sys-color-on-secondary-container, #1d192b));--_hover-state-layer-opacity: var(--md-filled-tonal-icon-button-hover-state-layer-opacity, 0.08);--_icon-color: var(--md-filled-tonal-icon-button-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_icon-size: var(--md-filled-tonal-icon-button-icon-size, 24px);--_pressed-icon-color: var(--md-filled-tonal-icon-button-pressed-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_pressed-state-layer-color: var(--md-filled-tonal-icon-button-pressed-state-layer-color, var(--md-sys-color-on-secondary-container, #1d192b));--_pressed-state-layer-opacity: var(--md-filled-tonal-icon-button-pressed-state-layer-opacity, 0.12);--_selected-container-color: var(--md-filled-tonal-icon-button-selected-container-color, var(--md-sys-color-secondary-container, #e8def8));--_toggle-selected-focus-icon-color: var(--md-filled-tonal-icon-button-toggle-selected-focus-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_toggle-selected-hover-icon-color: var(--md-filled-tonal-icon-button-toggle-selected-hover-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_toggle-selected-hover-state-layer-color: var(--md-filled-tonal-icon-button-toggle-selected-hover-state-layer-color, var(--md-sys-color-on-secondary-container, #1d192b));--_toggle-selected-icon-color: var(--md-filled-tonal-icon-button-toggle-selected-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_toggle-selected-pressed-icon-color: var(--md-filled-tonal-icon-button-toggle-selected-pressed-icon-color, var(--md-sys-color-on-secondary-container, #1d192b));--_toggle-selected-pressed-state-layer-color: var(--md-filled-tonal-icon-button-toggle-selected-pressed-state-layer-color, var(--md-sys-color-on-secondary-container, #1d192b));--_unselected-container-color: var(--md-filled-tonal-icon-button-unselected-container-color, var(--md-sys-color-surface-container-highest, #e6e0e9));--_toggle-focus-icon-color: var(--md-filled-tonal-icon-button-toggle-focus-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_toggle-hover-icon-color: var(--md-filled-tonal-icon-button-toggle-hover-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_toggle-hover-state-layer-color: var(--md-filled-tonal-icon-button-toggle-hover-state-layer-color, var(--md-sys-color-on-surface-variant, #49454f));--_toggle-icon-color: var(--md-filled-tonal-icon-button-toggle-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_toggle-pressed-icon-color: var(--md-filled-tonal-icon-button-toggle-pressed-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_toggle-pressed-state-layer-color: var(--md-filled-tonal-icon-button-toggle-pressed-state-layer-color, var(--md-sys-color-on-surface-variant, #49454f));--_container-shape-start-start: var(--md-filled-tonal-icon-button-container-shape-start-start, var(--md-filled-tonal-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-start-end: var(--md-filled-tonal-icon-button-container-shape-start-end, var(--md-filled-tonal-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-end: var(--md-filled-tonal-icon-button-container-shape-end-end, var(--md-filled-tonal-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)));--_container-shape-end-start: var(--md-filled-tonal-icon-button-container-shape-end-start, var(--md-filled-tonal-icon-button-container-shape, var(--md-sys-shape-corner-full, 9999px)))}.icon-button{color:var(--_icon-color)}.icon-button:hover{color:var(--_hover-icon-color)}.icon-button:focus{color:var(--_focus-icon-color)}.icon-button:active{color:var(--_pressed-icon-color)}.icon-button:is(:disabled,[aria-disabled=true]){color:var(--_disabled-icon-color)}.icon-button{--md-ripple-hover-color: var(--_hover-state-layer-color);--md-ripple-hover-opacity: var(--_hover-state-layer-opacity);--md-ripple-pressed-color: var(--_pressed-state-layer-color);--md-ripple-pressed-opacity: var(--_pressed-state-layer-opacity)}.icon-button::before{background-color:var(--_container-color);border-radius:inherit;content:"";inset:0;position:absolute;z-index:-1}.icon-button:is(:disabled,[aria-disabled=true])::before{background-color:var(--_disabled-container-color);opacity:var(--_disabled-container-opacity)}.icon-button:is(:disabled,[aria-disabled=true]) .icon{opacity:var(--_disabled-icon-opacity)}.toggle-filled-tonal:not(:disabled,[aria-disabled=true]){color:var(--_toggle-icon-color)}.toggle-filled-tonal:not(:disabled,[aria-disabled=true]):hover{color:var(--_toggle-hover-icon-color)}.toggle-filled-tonal:not(:disabled,[aria-disabled=true]):focus{color:var(--_toggle-focus-icon-color)}.toggle-filled-tonal:not(:disabled,[aria-disabled=true]):active{color:var(--_toggle-pressed-icon-color)}.toggle-filled-tonal{--md-ripple-hover-color: var(--_toggle-hover-state-layer-color);--md-ripple-pressed-color: var(--_toggle-pressed-state-layer-color)}.toggle-filled-tonal:not(:disabled,[aria-disabled=true])::before{background-color:var(--_unselected-container-color)}.selected:not(:disabled,[aria-disabled=true]){color:var(--_toggle-selected-icon-color)}.selected:not(:disabled,[aria-disabled=true]):hover{color:var(--_toggle-selected-hover-icon-color)}.selected:not(:disabled,[aria-disabled=true]):focus{color:var(--_toggle-selected-focus-icon-color)}.selected:not(:disabled,[aria-disabled=true]):active{color:var(--_toggle-selected-pressed-icon-color)}.selected{--md-ripple-hover-color: var(--_toggle-selected-hover-state-layer-color);--md-ripple-pressed-color: var(--_toggle-selected-pressed-state-layer-color)}.selected:not(:disabled,[aria-disabled=true])::before{background-color:var(--_selected-container-color)}
`;let Rr=class extends q{getRenderClasses(){return{...super.getRenderClasses(),"filled-tonal":!0,"toggle-filled-tonal":this.toggle}}};Rr.styles=[mo,Ta];Rr=c([B("md-filled-tonal-icon-button")],Rr);const Ia=C`:host{--_disabled-icon-color: var(--md-icon-button-disabled-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-icon-opacity: var(--md-icon-button-disabled-icon-opacity, 0.38);--_icon-size: var(--md-icon-button-icon-size, 24px);--_selected-focus-icon-color: var(--md-icon-button-selected-focus-icon-color, var(--md-sys-color-primary, #6750a4));--_selected-hover-icon-color: var(--md-icon-button-selected-hover-icon-color, var(--md-sys-color-primary, #6750a4));--_selected-hover-state-layer-color: var(--md-icon-button-selected-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--_selected-hover-state-layer-opacity: var(--md-icon-button-selected-hover-state-layer-opacity, 0.08);--_selected-icon-color: var(--md-icon-button-selected-icon-color, var(--md-sys-color-primary, #6750a4));--_selected-pressed-icon-color: var(--md-icon-button-selected-pressed-icon-color, var(--md-sys-color-primary, #6750a4));--_selected-pressed-state-layer-color: var(--md-icon-button-selected-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--_selected-pressed-state-layer-opacity: var(--md-icon-button-selected-pressed-state-layer-opacity, 0.12);--_state-layer-height: var(--md-icon-button-state-layer-height, 40px);--_state-layer-shape: var(--md-icon-button-state-layer-shape, var(--md-sys-shape-corner-full, 9999px));--_state-layer-width: var(--md-icon-button-state-layer-width, 40px);--_focus-icon-color: var(--md-icon-button-focus-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-icon-color: var(--md-icon-button-hover-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-state-layer-color: var(--md-icon-button-hover-state-layer-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-state-layer-opacity: var(--md-icon-button-hover-state-layer-opacity, 0.08);--_icon-color: var(--md-icon-button-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_pressed-icon-color: var(--md-icon-button-pressed-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_pressed-state-layer-color: var(--md-icon-button-pressed-state-layer-color, var(--md-sys-color-on-surface-variant, #49454f));--_pressed-state-layer-opacity: var(--md-icon-button-pressed-state-layer-opacity, 0.12);--_container-shape-start-start: 0;--_container-shape-start-end: 0;--_container-shape-end-end: 0;--_container-shape-end-start: 0;--_container-height: 0;--_container-width: 0;height:var(--_state-layer-height);width:var(--_state-layer-width)}:host([touch-target=wrapper]){margin:max(0px,(48px - var(--_state-layer-height))/2) max(0px,(48px - var(--_state-layer-width))/2)}md-focus-ring{--md-focus-ring-shape-start-start: var(--_state-layer-shape);--md-focus-ring-shape-start-end: var(--_state-layer-shape);--md-focus-ring-shape-end-end: var(--_state-layer-shape);--md-focus-ring-shape-end-start: var(--_state-layer-shape)}.standard{background-color:rgba(0,0,0,0);color:var(--_icon-color);--md-ripple-hover-color: var(--_hover-state-layer-color);--md-ripple-hover-opacity: var(--_hover-state-layer-opacity);--md-ripple-pressed-color: var(--_pressed-state-layer-color);--md-ripple-pressed-opacity: var(--_pressed-state-layer-opacity)}.standard:hover{color:var(--_hover-icon-color)}.standard:focus{color:var(--_focus-icon-color)}.standard:active{color:var(--_pressed-icon-color)}.standard:is(:disabled,[aria-disabled=true]){color:var(--_disabled-icon-color)}md-ripple{border-radius:var(--_state-layer-shape)}.standard:is(:disabled,[aria-disabled=true]){opacity:var(--_disabled-icon-opacity)}.selected:not(:disabled,[aria-disabled=true]){color:var(--_selected-icon-color)}.selected:not(:disabled,[aria-disabled=true]):hover{color:var(--_selected-hover-icon-color)}.selected:not(:disabled,[aria-disabled=true]):focus{color:var(--_selected-focus-icon-color)}.selected:not(:disabled,[aria-disabled=true]):active{color:var(--_selected-pressed-icon-color)}.selected{--md-ripple-hover-color: var(--_selected-hover-state-layer-color);--md-ripple-hover-opacity: var(--_selected-hover-state-layer-opacity);--md-ripple-pressed-color: var(--_selected-pressed-state-layer-color);--md-ripple-pressed-opacity: var(--_selected-pressed-state-layer-opacity)}
`;let Lr=class extends q{getRenderClasses(){return{...super.getRenderClasses(),standard:!0}}};Lr.styles=[mo,Ia];Lr=c([B("md-icon-button")],Lr);const Ii="important",Sa=" !"+Ii,Or=io(class extends no{constructor(o){if(super(o),o.type!==ge.ATTRIBUTE||o.name!=="style"||o.strings?.length>2)throw Error("The `styleMap` directive must be used in the `style` attribute and must be the only part in the attribute.")}render(o){return Object.keys(o).reduce(((e,t)=>{const r=o[t];return r==null?e:e+`${t=t.includes("-")?t:t.replace(/(?:^(webkit|moz|ms|o)|)(?=[A-Z])/g,"-$&").toLowerCase()}:${r};`}),"")}update(o,[e]){const{style:t}=o.element;if(this.ft===void 0)return this.ft=new Set(Object.keys(e)),this.render(e);for(const r of this.ft)e[r]==null&&(this.ft.delete(r),r.includes("-")?t.removeProperty(r):t[r]=null);for(const r in e){const i=e[r];if(i!=null){this.ft.add(r);const n=typeof i=="string"&&i.endsWith(Sa);r.includes("-")||n?t.setProperty(r,n?i.slice(0,-11):i,n?Ii:""):t[r]=i}}return Z}});function Si(o,e=de){const t=Kt(o,e);return t&&(t.tabIndex=0,t.focus()),t}function Ri(o,e=de){const t=Li(o,e);return t&&(t.tabIndex=0,t.focus()),t}function Ra(o,e=de){const t=Xe(o,e);return t&&(t.item.tabIndex=-1),t}function Xe(o,e=de){for(let t=0;t<o.length;t++){const r=o[t];if(r.tabIndex===0&&e(r))return{item:r,index:t}}return null}function Kt(o,e=de){for(const t of o)if(e(t))return t;return null}function Li(o,e=de){for(let t=o.length-1;t>=0;t--){const r=o[t];if(e(r))return r}return null}function La(o,e,t=de,r=!0){for(let i=1;i<o.length;i++){const n=(i+e)%o.length;if(n<e&&!r)return null;const a=o[n];if(t(a))return a}return o[e]?o[e]:null}function Oa(o,e,t=de,r=!0){for(let i=1;i<o.length;i++){const n=(e-i+o.length)%o.length;if(n>e&&!r)return null;const a=o[n];if(t(a))return a}return o[e]?o[e]:null}function Wo(o,e,t=de,r=!0){if(e){const i=La(o,e.index,t,r);return i&&(i.tabIndex=0,i.focus()),i}else return Si(o,t)}function jo(o,e,t=de,r=!0){if(e){const i=Oa(o,e.index,t,r);return i&&(i.tabIndex=0,i.focus()),i}else return Ri(o,t)}function ft(){return new Event("deactivate-items",{bubbles:!0,composed:!0})}function Pa(){return new Event("request-activation",{bubbles:!0,composed:!0})}function de(o){return!o.disabled}const V={ArrowDown:"ArrowDown",ArrowLeft:"ArrowLeft",ArrowUp:"ArrowUp",ArrowRight:"ArrowRight",Home:"Home",End:"End"};class za{constructor(e){this.handleKeydown=d=>{const p=d.key;if(d.defaultPrevented||!this.isNavigableKey(p))return;const m=this.items;if(!m.length)return;const v=Xe(m,this.isActivatable);d.preventDefault();const g=this.isRtl(),b=g?V.ArrowRight:V.ArrowLeft,A=g?V.ArrowLeft:V.ArrowRight;let T=null;switch(p){case V.ArrowDown:case A:T=Wo(m,v,this.isActivatable,this.wrapNavigation());break;case V.ArrowUp:case b:T=jo(m,v,this.isActivatable,this.wrapNavigation());break;case V.Home:T=Si(m,this.isActivatable);break;case V.End:T=Ri(m,this.isActivatable);break}T&&v&&v.item!==T&&(v.item.tabIndex=-1)},this.onDeactivateItems=()=>{const d=this.items;for(const p of d)this.deactivateItem(p)},this.onRequestActivation=d=>{this.onDeactivateItems();const p=d.target;this.activateItem(p),p.focus()},this.onSlotchange=()=>{const d=this.items;let p=!1;for(const v of d){if(!v.disabled&&v.tabIndex>-1&&!p){p=!0,v.tabIndex=0;continue}v.tabIndex=-1}if(p)return;const m=Kt(d,this.isActivatable);m&&(m.tabIndex=0)};const{isItem:t,getPossibleItems:r,isRtl:i,deactivateItem:n,activateItem:a,isNavigableKey:s,isActivatable:l,wrapNavigation:u}=e;this.isItem=t,this.getPossibleItems=r,this.isRtl=i,this.deactivateItem=n,this.activateItem=a,this.isNavigableKey=s,this.isActivatable=l,this.wrapNavigation=u??(()=>!0)}get items(){const e=this.getPossibleItems(),t=[];for(const r of e){if(this.isItem(r)){t.push(r);continue}const n=r.item;n&&this.isItem(n)&&t.push(n)}return t}activateNextItem(){const e=this.items,t=Xe(e,this.isActivatable);return t&&(t.item.tabIndex=-1),Wo(e,t,this.isActivatable,this.wrapNavigation())}activatePreviousItem(){const e=this.items,t=Xe(e,this.isActivatable);return t&&(t.item.tabIndex=-1),jo(e,t,this.isActivatable,this.wrapNavigation())}}function Ba(o,e){return new CustomEvent("close-menu",{bubbles:!0,composed:!0,detail:{initiator:o,reason:e,itemPath:[o]}})}const Ko=Ba;function Ma(){return new Event("deactivate-typeahead",{bubbles:!0,composed:!0})}function nr(){return new Event("activate-typeahead",{bubbles:!0,composed:!0})}const ve={RIGHT:"ArrowRight",LEFT:"ArrowLeft"},Ze={SPACE:"Space",ENTER:"Enter"},Pr={CLICK_SELECTION:"click-selection",KEYDOWN:"keydown"},zr={ESCAPE:"Escape",SPACE:Ze.SPACE,ENTER:Ze.ENTER};function Oi(o){return Object.values(zr).some(e=>e===o)}function Yo(o,e){const t=new Event("md-contains",{bubbles:!0,composed:!0});let r=[];const i=a=>{r=a.composedPath()};return e.addEventListener("md-contains",i),o.dispatchEvent(t),e.removeEventListener("md-contains",i),r.length>0}const Re={NONE:"none",LIST_ROOT:"list-root",FIRST_ITEM:"first-item",LAST_ITEM:"last-item"};const Pt={END_START:"end-start",START_START:"start-start",START_END:"start-end"};class Da{constructor(e,t){this.host=e,this.getProperties=t,this.surfaceStylesInternal={display:"none"},this.lastValues={isOpen:!1},this.host.addController(this)}get surfaceStyles(){return this.surfaceStylesInternal}async position(){const{surfaceEl:e,anchorEl:t,anchorCorner:r,surfaceCorner:i,positioning:n,xOffset:a,yOffset:s,disableBlockFlip:l,disableInlineFlip:u,repositionStrategy:d}=this.getProperties(),p=r.toLowerCase().trim(),m=i.toLowerCase().trim();if(!e||!t)return;const v=window.innerWidth,g=window.innerHeight,b=document.createElement("div");b.style.opacity="0",b.style.position="fixed",b.style.display="block",b.style.inset="0",document.body.appendChild(b);const A=b.getBoundingClientRect();b.remove();const T=window.innerHeight-A.bottom,E=window.innerWidth-A.right;this.surfaceStylesInternal={display:"block",opacity:"0"},this.host.requestUpdate(),await this.host.updateComplete,e.popover&&e.isConnected&&e.showPopover();const z=e.getSurfacePositionClientRect?e.getSurfacePositionClientRect():e.getBoundingClientRect(),N=t.getSurfacePositionClientRect?t.getSurfacePositionClientRect():t.getBoundingClientRect(),[R,X]=m.split("-"),[K,xe]=p.split("-"),ut=getComputedStyle(e).direction==="ltr";let{blockInset:Ie,blockOutOfBoundsCorrection:ie,surfaceBlockProperty:Io}=this.calculateBlock({surfaceRect:z,anchorRect:N,anchorBlock:K,surfaceBlock:R,yOffset:s,positioning:n,windowInnerHeight:g,blockScrollbarHeight:T});if(ie&&!l){const Jt=R==="start"?"end":"start",er=K==="start"?"end":"start",ue=this.calculateBlock({surfaceRect:z,anchorRect:N,anchorBlock:er,surfaceBlock:Jt,yOffset:s,positioning:n,windowInnerHeight:g,blockScrollbarHeight:T});ie>ue.blockOutOfBoundsCorrection&&(Ie=ue.blockInset,ie=ue.blockOutOfBoundsCorrection,Io=ue.surfaceBlockProperty)}let{inlineInset:ht,inlineOutOfBoundsCorrection:Se,surfaceInlineProperty:So}=this.calculateInline({surfaceRect:z,anchorRect:N,anchorInline:xe,surfaceInline:X,xOffset:a,positioning:n,isLTR:ut,windowInnerWidth:v,inlineScrollbarWidth:E});if(Se&&!u){const Jt=X==="start"?"end":"start",er=xe==="start"?"end":"start",ue=this.calculateInline({surfaceRect:z,anchorRect:N,anchorInline:er,surfaceInline:Jt,xOffset:a,positioning:n,isLTR:ut,windowInnerWidth:v,inlineScrollbarWidth:E});Math.abs(Se)>Math.abs(ue.inlineOutOfBoundsCorrection)&&(ht=ue.inlineInset,Se=ue.inlineOutOfBoundsCorrection,So=ue.surfaceInlineProperty)}d==="move"&&(Ie=Ie-ie,ht=ht-Se),this.surfaceStylesInternal={display:"block",opacity:"1",[Io]:`${Ie}px`,[So]:`${ht}px`},d==="resize"&&(ie&&(this.surfaceStylesInternal.height=`${z.height-ie}px`),Se&&(this.surfaceStylesInternal.width=`${z.width-Se}px`)),this.host.requestUpdate()}calculateBlock(e){const{surfaceRect:t,anchorRect:r,anchorBlock:i,surfaceBlock:n,yOffset:a,positioning:s,windowInnerHeight:l,blockScrollbarHeight:u}=e,d=s==="fixed"||s==="document"?1:0,p=s==="document"?1:0,m=n==="start"?1:0,v=n==="end"?1:0,b=(i!==n?1:0)*r.height+a,A=m*r.top+v*(l-r.bottom-u),T=m*window.scrollY-v*window.scrollY,E=Math.abs(Math.min(0,l-A-b-t.height));return{blockInset:d*A+p*T+b,blockOutOfBoundsCorrection:E,surfaceBlockProperty:n==="start"?"inset-block-start":"inset-block-end"}}calculateInline(e){const{isLTR:t,surfaceInline:r,anchorInline:i,anchorRect:n,surfaceRect:a,xOffset:s,positioning:l,windowInnerWidth:u,inlineScrollbarWidth:d}=e,p=l==="fixed"||l==="document"?1:0,m=l==="document"?1:0,v=t?1:0,g=t?0:1,b=r==="start"?1:0,A=r==="end"?1:0,E=(i!==r?1:0)*n.width+s,z=b*n.left+A*(u-n.right-d),N=b*(u-n.right-d)+A*n.left,R=v*z+g*N,X=b*window.scrollX-A*window.scrollX,K=A*window.scrollX-b*window.scrollX,xe=v*X+g*K,ut=Math.abs(Math.min(0,u-R-E-a.width)),Ie=p*R+E+m*xe;let ie=r==="start"?"inset-inline-start":"inset-inline-end";return(l==="document"||l==="fixed")&&(r==="start"&&t||r==="end"&&!t?ie="left":ie="right"),{inlineInset:Ie,inlineOutOfBoundsCorrection:ut,surfaceInlineProperty:ie}}hostUpdate(){this.onUpdate()}hostUpdated(){this.onUpdate()}async onUpdate(){const e=this.getProperties();let t=!1;for(const[a,s]of Object.entries(e))if(t=t||s!==this.lastValues[a],t)break;const r=this.lastValues.isOpen!==e.isOpen,i=!!e.anchorEl,n=!!e.surfaceEl;t&&i&&n&&(this.lastValues.isOpen=e.isOpen,e.isOpen?(this.lastValues=e,await this.position(),e.onOpen()):r&&(await e.beforeClose(),this.close(),e.onClose()))}close(){this.surfaceStylesInternal={display:"none"},this.host.requestUpdate();const e=this.getProperties().surfaceEl;e?.popover&&e?.isConnected&&e.hidePopover()}}const ee={INDEX:0,ITEM:1,TEXT:2};class Na{constructor(e){this.getProperties=e,this.typeaheadRecords=[],this.typaheadBuffer="",this.cancelTypeaheadTimeout=0,this.isTypingAhead=!1,this.lastActiveRecord=null,this.onKeydown=t=>{this.isTypingAhead?this.typeahead(t):this.beginTypeahead(t)},this.endTypeahead=()=>{this.isTypingAhead=!1,this.typaheadBuffer="",this.typeaheadRecords=[]}}get items(){return this.getProperties().getItems()}get active(){return this.getProperties().active}beginTypeahead(e){this.active&&(e.code==="Space"||e.code==="Enter"||e.code.startsWith("Arrow")||e.code==="Escape"||(this.isTypingAhead=!0,this.typeaheadRecords=this.items.map((t,r)=>[r,t,t.typeaheadText.trim().toLowerCase()]),this.lastActiveRecord=this.typeaheadRecords.find(t=>t[ee.ITEM].tabIndex===0)??null,this.lastActiveRecord&&(this.lastActiveRecord[ee.ITEM].tabIndex=-1),this.typeahead(e)))}typeahead(e){if(e.defaultPrevented)return;if(clearTimeout(this.cancelTypeaheadTimeout),e.code==="Enter"||e.code.startsWith("Arrow")||e.code==="Escape"){this.endTypeahead(),this.lastActiveRecord&&(this.lastActiveRecord[ee.ITEM].tabIndex=-1);return}e.code==="Space"&&e.preventDefault(),this.cancelTypeaheadTimeout=setTimeout(this.endTypeahead,this.getProperties().typeaheadBufferTime),this.typaheadBuffer+=e.key.toLowerCase();const t=this.lastActiveRecord?this.lastActiveRecord[ee.INDEX]:-1,r=this.typeaheadRecords.length,i=l=>(l[ee.INDEX]+r-t)%r,n=this.typeaheadRecords.filter(l=>!l[ee.ITEM].disabled&&l[ee.TEXT].startsWith(this.typaheadBuffer)).sort((l,u)=>i(l)-i(u));if(n.length===0){clearTimeout(this.cancelTypeaheadTimeout),this.lastActiveRecord&&(this.lastActiveRecord[ee.ITEM].tabIndex=-1),this.endTypeahead();return}const a=this.typaheadBuffer.length===1;let s;this.lastActiveRecord===n[0]&&a?s=n[1]??n[0]:s=n[0],this.lastActiveRecord&&(this.lastActiveRecord[ee.ITEM].tabIndex=-1),this.lastActiveRecord=s,s[ee.ITEM].tabIndex=0,s[ee.ITEM].focus()}}const Fa=200,Pi=new Set([V.ArrowDown,V.ArrowUp,V.Home,V.End]),qa=new Set([V.ArrowLeft,V.ArrowRight,...Pi]);function Ha(o=document){let e=o.activeElement;for(;e&&e?.shadowRoot?.activeElement;)e=e.shadowRoot.activeElement;return e}class O extends S{get openDirection(){return this.menuCorner.split("-")[0]==="start"?"DOWN":"UP"}get anchorElement(){return this.anchor?this.getRootNode().querySelector(`#${this.anchor}`):this.currentAnchorElement}set anchorElement(e){this.currentAnchorElement=e,this.requestUpdate("anchorElement")}constructor(){super(),this.anchor="",this.positioning="absolute",this.quick=!1,this.hasOverflow=!1,this.open=!1,this.xOffset=0,this.yOffset=0,this.noHorizontalFlip=!1,this.noVerticalFlip=!1,this.typeaheadDelay=Fa,this.anchorCorner=Pt.END_START,this.menuCorner=Pt.START_START,this.stayOpenOnOutsideClick=!1,this.stayOpenOnFocusout=!1,this.skipRestoreFocus=!1,this.defaultFocus=Re.FIRST_ITEM,this.noNavigationWrap=!1,this.typeaheadActive=!0,this.isSubmenu=!1,this.pointerPath=[],this.isRepositioning=!1,this.openCloseAnimationSignal=qn(),this.listController=new za({isItem:e=>e.hasAttribute("md-menu-item"),getPossibleItems:()=>this.slotItems,isRtl:()=>getComputedStyle(this).direction==="rtl",deactivateItem:e=>{e.selected=!1,e.tabIndex=-1},activateItem:e=>{e.selected=!0,e.tabIndex=0},isNavigableKey:e=>{if(!this.isSubmenu)return qa.has(e);const r=getComputedStyle(this).direction==="rtl"?V.ArrowLeft:V.ArrowRight;return e===r?!0:Pi.has(e)},wrapNavigation:()=>!this.noNavigationWrap}),this.lastFocusedElement=null,this.typeaheadController=new Na(()=>({getItems:()=>this.items,typeaheadBufferTime:this.typeaheadDelay,active:this.typeaheadActive})),this.currentAnchorElement=null,this.internals=this.attachInternals(),this.menuPositionController=new Da(this,()=>({anchorCorner:this.anchorCorner,surfaceCorner:this.menuCorner,surfaceEl:this.surfaceEl,anchorEl:this.anchorElement,positioning:this.positioning==="popover"?"document":this.positioning,isOpen:this.open,xOffset:this.xOffset,yOffset:this.yOffset,disableBlockFlip:this.noVerticalFlip,disableInlineFlip:this.noHorizontalFlip,onOpen:this.onOpened,beforeClose:this.beforeClose,onClose:this.onClosed,repositionStrategy:this.hasOverflow&&this.positioning!=="popover"?"move":"resize"})),this.onWindowResize=()=>{this.isRepositioning||this.positioning!=="document"&&this.positioning!=="fixed"&&this.positioning!=="popover"||(this.isRepositioning=!0,this.reposition(),this.isRepositioning=!1)},this.handleFocusout=async e=>{const t=this.anchorElement;if(this.stayOpenOnFocusout||!this.open||this.pointerPath.includes(t))return;if(e.relatedTarget){if(Yo(e.relatedTarget,this)||this.pointerPath.length!==0&&Yo(e.relatedTarget,t))return}else if(this.pointerPath.includes(this))return;const r=this.skipRestoreFocus;this.skipRestoreFocus=!0,this.close(),await this.updateComplete,this.skipRestoreFocus=r},this.onOpened=async()=>{this.lastFocusedElement=Ha();const e=this.items,t=Xe(e);t&&this.defaultFocus!==Re.NONE&&(t.item.tabIndex=-1);let r=!this.quick;switch(this.quick?this.dispatchEvent(new Event("opening")):r=!!await this.animateOpen(),this.defaultFocus){case Re.FIRST_ITEM:const i=Kt(e);i&&(i.tabIndex=0,i.focus(),await i.updateComplete);break;case Re.LAST_ITEM:const n=Li(e);n&&(n.tabIndex=0,n.focus(),await n.updateComplete);break;case Re.LIST_ROOT:this.focus();break;default:case Re.NONE:break}r||this.dispatchEvent(new Event("opened"))},this.beforeClose=async()=>{this.open=!1,this.skipRestoreFocus||this.lastFocusedElement?.focus?.(),this.quick||await this.animateClose()},this.onClosed=()=>{this.quick&&(this.dispatchEvent(new Event("closing")),this.dispatchEvent(new Event("closed")))},this.onWindowPointerdown=e=>{this.pointerPath=e.composedPath()},this.onDocumentClick=e=>{if(!this.open)return;const t=e.composedPath();!this.stayOpenOnOutsideClick&&!t.includes(this)&&!t.includes(this.anchorElement)&&(this.open=!1)},this.internals.role="menu",this.addEventListener("keydown",this.handleKeydown),this.addEventListener("keydown",this.captureKeydown,{capture:!0}),this.addEventListener("focusout",this.handleFocusout)}get items(){return this.listController.items}willUpdate(e){if(e.has("open")){if(this.open){this.removeAttribute("aria-hidden");return}this.setAttribute("aria-hidden","true")}}update(e){e.has("open")&&(this.open?this.setUpGlobalEventListeners():this.cleanUpGlobalEventListeners()),e.has("positioning")&&this.positioning==="popover"&&!this.showPopover&&(this.positioning="fixed"),super.update(e)}connectedCallback(){super.connectedCallback(),this.open&&this.setUpGlobalEventListeners()}disconnectedCallback(){super.disconnectedCallback(),this.cleanUpGlobalEventListeners()}getBoundingClientRect(){return this.surfaceEl?this.surfaceEl.getBoundingClientRect():super.getBoundingClientRect()}getClientRects(){return this.surfaceEl?this.surfaceEl.getClientRects():super.getClientRects()}render(){return this.renderSurface()}renderSurface(){return x`
      <div
        class="menu ${J(this.getSurfaceClasses())}"
        style=${Or(this.menuPositionController.surfaceStyles)}
        popover=${this.positioning==="popover"?"manual":f}>
        ${this.renderElevation()}
        <div class="items">
          <div class="item-padding"> ${this.renderMenuItems()} </div>
        </div>
      </div>
    `}renderMenuItems(){return x`<slot
      @close-menu=${this.onCloseMenu}
      @deactivate-items=${this.onDeactivateItems}
      @request-activation=${this.onRequestActivation}
      @deactivate-typeahead=${this.handleDeactivateTypeahead}
      @activate-typeahead=${this.handleActivateTypeahead}
      @stay-open-on-focusout=${this.handleStayOpenOnFocusout}
      @close-on-focusout=${this.handleCloseOnFocusout}
      @slotchange=${this.listController.onSlotchange}></slot>`}renderElevation(){return x`<md-elevation part="elevation"></md-elevation>`}getSurfaceClasses(){return{open:this.open,fixed:this.positioning==="fixed","has-overflow":this.hasOverflow}}captureKeydown(e){e.target===this&&!e.defaultPrevented&&Oi(e.code)&&(e.preventDefault(),this.close()),this.typeaheadController.onKeydown(e)}async animateOpen(){const e=this.surfaceEl,t=this.slotEl;if(!e||!t)return!0;const r=this.openDirection;this.dispatchEvent(new Event("opening")),e.classList.toggle("animating",!0);const i=this.openCloseAnimationSignal.start(),n=e.offsetHeight,a=r==="UP",s=this.items,l=500,u=50,d=250,p=(l-d)/s.length,m=e.animate([{height:"0px"},{height:`${n}px`}],{duration:l,easing:ae.EMPHASIZED}),v=t.animate([{transform:a?`translateY(-${n}px)`:""},{transform:""}],{duration:l,easing:ae.EMPHASIZED}),g=e.animate([{opacity:0},{opacity:1}],u),b=[];for(let E=0;E<s.length;E++){const z=a?s.length-1-E:E,N=s[z],R=N.animate([{opacity:0},{opacity:1}],{duration:d,delay:p*E});N.classList.toggle("md-menu-hidden",!0),R.addEventListener("finish",()=>{N.classList.toggle("md-menu-hidden",!1)}),b.push([N,R])}let A=E=>{};const T=new Promise(E=>{A=E});return i.addEventListener("abort",()=>{m.cancel(),v.cancel(),g.cancel(),b.forEach(([E,z])=>{E.classList.toggle("md-menu-hidden",!1),z.cancel()}),A(!0)}),m.addEventListener("finish",()=>{e.classList.toggle("animating",!1),this.openCloseAnimationSignal.finish(),A(!1)}),await T}animateClose(){let e;const t=new Promise(R=>{e=R}),r=this.surfaceEl,i=this.slotEl;if(!r||!i)return e(!1),t;const a=this.openDirection==="UP";this.dispatchEvent(new Event("closing")),r.classList.toggle("animating",!0);const s=this.openCloseAnimationSignal.start(),l=r.offsetHeight,u=this.items,d=150,p=50,m=d-p,v=50,g=50,b=.35,A=(d-g-v)/u.length,T=r.animate([{height:`${l}px`},{height:`${l*b}px`}],{duration:d,easing:ae.EMPHASIZED_ACCELERATE}),E=i.animate([{transform:""},{transform:a?`translateY(-${l*(1-b)}px)`:""}],{duration:d,easing:ae.EMPHASIZED_ACCELERATE}),z=r.animate([{opacity:1},{opacity:0}],{duration:p,delay:m}),N=[];for(let R=0;R<u.length;R++){const X=a?R:u.length-1-R,K=u[X],xe=K.animate([{opacity:1},{opacity:0}],{duration:v,delay:g+A*R});xe.addEventListener("finish",()=>{K.classList.toggle("md-menu-hidden",!0)}),N.push([K,xe])}return s.addEventListener("abort",()=>{T.cancel(),E.cancel(),z.cancel(),N.forEach(([R,X])=>{X.cancel(),R.classList.toggle("md-menu-hidden",!1)}),e(!1)}),T.addEventListener("finish",()=>{r.classList.toggle("animating",!1),N.forEach(([R])=>{R.classList.toggle("md-menu-hidden",!1)}),this.openCloseAnimationSignal.finish(),this.dispatchEvent(new Event("closed")),e(!0)}),t}handleKeydown(e){this.pointerPath=[],this.listController.handleKeydown(e)}setUpGlobalEventListeners(){document.addEventListener("click",this.onDocumentClick,{capture:!0}),window.addEventListener("pointerdown",this.onWindowPointerdown),document.addEventListener("resize",this.onWindowResize,{passive:!0}),window.addEventListener("resize",this.onWindowResize,{passive:!0})}cleanUpGlobalEventListeners(){document.removeEventListener("click",this.onDocumentClick,{capture:!0}),window.removeEventListener("pointerdown",this.onWindowPointerdown),document.removeEventListener("resize",this.onWindowResize),window.removeEventListener("resize",this.onWindowResize)}onCloseMenu(){this.close()}onDeactivateItems(e){e.stopPropagation(),this.listController.onDeactivateItems()}onRequestActivation(e){e.stopPropagation(),this.listController.onRequestActivation(e)}handleDeactivateTypeahead(e){e.stopPropagation(),this.typeaheadActive=!1}handleActivateTypeahead(e){e.stopPropagation(),this.typeaheadActive=!0}handleStayOpenOnFocusout(e){e.stopPropagation(),this.stayOpenOnFocusout=!0}handleCloseOnFocusout(e){e.stopPropagation(),this.stayOpenOnFocusout=!1}close(){this.open=!1,this.slotItems.forEach(t=>{t.close?.()})}show(){this.open=!0}activateNextItem(){return this.listController.activateNextItem()??null}activatePreviousItem(){return this.listController.activatePreviousItem()??null}reposition(){this.open&&this.menuPositionController.position()}}c([L(".menu")],O.prototype,"surfaceEl",void 0);c([L("slot")],O.prototype,"slotEl",void 0);c([h()],O.prototype,"anchor",void 0);c([h()],O.prototype,"positioning",void 0);c([h({type:Boolean})],O.prototype,"quick",void 0);c([h({type:Boolean,attribute:"has-overflow"})],O.prototype,"hasOverflow",void 0);c([h({type:Boolean,reflect:!0})],O.prototype,"open",void 0);c([h({type:Number,attribute:"x-offset"})],O.prototype,"xOffset",void 0);c([h({type:Number,attribute:"y-offset"})],O.prototype,"yOffset",void 0);c([h({type:Boolean,attribute:"no-horizontal-flip"})],O.prototype,"noHorizontalFlip",void 0);c([h({type:Boolean,attribute:"no-vertical-flip"})],O.prototype,"noVerticalFlip",void 0);c([h({type:Number,attribute:"typeahead-delay"})],O.prototype,"typeaheadDelay",void 0);c([h({attribute:"anchor-corner"})],O.prototype,"anchorCorner",void 0);c([h({attribute:"menu-corner"})],O.prototype,"menuCorner",void 0);c([h({type:Boolean,attribute:"stay-open-on-outside-click"})],O.prototype,"stayOpenOnOutsideClick",void 0);c([h({type:Boolean,attribute:"stay-open-on-focusout"})],O.prototype,"stayOpenOnFocusout",void 0);c([h({type:Boolean,attribute:"skip-restore-focus"})],O.prototype,"skipRestoreFocus",void 0);c([h({attribute:"default-focus"})],O.prototype,"defaultFocus",void 0);c([h({type:Boolean,attribute:"no-navigation-wrap"})],O.prototype,"noNavigationWrap",void 0);c([fe({flatten:!0})],O.prototype,"slotItems",void 0);c([F()],O.prototype,"typeaheadActive",void 0);const Ua=C`:host{--md-elevation-level: var(--md-menu-container-elevation, 2);--md-elevation-shadow-color: var(--md-menu-container-shadow-color, var(--md-sys-color-shadow, #000));min-width:112px;color:unset;display:contents}md-focus-ring{--md-focus-ring-shape: var(--md-menu-container-shape, var(--md-sys-shape-corner-extra-small, 4px))}.menu{border-radius:var(--md-menu-container-shape, var(--md-sys-shape-corner-extra-small, 4px));display:none;inset:auto;border:none;padding:0px;overflow:visible;background-color:rgba(0,0,0,0);color:inherit;opacity:0;z-index:20;position:absolute;user-select:none;max-height:inherit;height:inherit;min-width:inherit;max-width:inherit;scrollbar-width:inherit}.menu::backdrop{display:none}.fixed{position:fixed}.items{display:block;list-style-type:none;margin:0;outline:none;box-sizing:border-box;background-color:var(--md-menu-container-color, var(--md-sys-color-surface-container, #f3edf7));height:inherit;max-height:inherit;overflow:auto;min-width:inherit;max-width:inherit;border-radius:inherit;scrollbar-width:inherit}.item-padding{padding-block:var(--md-menu-top-space, 8px) var(--md-menu-bottom-space, 8px)}.has-overflow:not([popover]) .items{overflow:visible}.has-overflow.animating .items,.animating .items{overflow:hidden}.has-overflow.animating .items{pointer-events:none}.animating ::slotted(.md-menu-hidden){opacity:0}slot{display:block;height:inherit;max-height:inherit}::slotted(:is(md-divider,[role=separator])){margin:8px 0}@media(forced-colors: active){.menu{border-style:solid;border-color:CanvasText;border-width:1px}}
`;let Br=class extends O{};Br.styles=[Ua];Br=c([B("md-menu")],Br);class fo extends S{constructor(){super(...arguments),this.multiline=!1}render(){return x`
      <slot name="container"></slot>
      <slot class="non-text" name="start"></slot>
      <div class="text">
        <slot name="overline" @slotchange=${this.handleTextSlotChange}></slot>
        <slot
          class="default-slot"
          @slotchange=${this.handleTextSlotChange}></slot>
        <slot name="headline" @slotchange=${this.handleTextSlotChange}></slot>
        <slot
          name="supporting-text"
          @slotchange=${this.handleTextSlotChange}></slot>
      </div>
      <slot class="non-text" name="trailing-supporting-text"></slot>
      <slot class="non-text" name="end"></slot>
    `}handleTextSlotChange(){let e=!1,t=0;for(const r of this.textSlots)if(Va(r)&&(t+=1),t>1){e=!0;break}this.multiline=e}}c([h({type:Boolean,reflect:!0})],fo.prototype,"multiline",void 0);c([wn(".text slot")],fo.prototype,"textSlots",void 0);function Va(o){for(const e of o.assignedNodes({flatten:!0})){const t=e.nodeType===Node.ELEMENT_NODE,r=e.nodeType===Node.TEXT_NODE&&e.textContent?.match(/\S/);if(t||r)return!0}return!1}const Wa=C`:host{color:var(--md-sys-color-on-surface, #1d1b20);font-family:var(--md-sys-typescale-body-large-font, var(--md-ref-typeface-plain, Roboto));font-size:var(--md-sys-typescale-body-large-size, 1rem);font-weight:var(--md-sys-typescale-body-large-weight, var(--md-ref-typeface-weight-regular, 400));line-height:var(--md-sys-typescale-body-large-line-height, 1.5rem);align-items:center;box-sizing:border-box;display:flex;gap:16px;min-height:56px;overflow:hidden;padding:12px 16px;position:relative;text-overflow:ellipsis}:host([multiline]){min-height:72px}[name=overline]{color:var(--md-sys-color-on-surface-variant, #49454f);font-family:var(--md-sys-typescale-label-small-font, var(--md-ref-typeface-plain, Roboto));font-size:var(--md-sys-typescale-label-small-size, 0.6875rem);font-weight:var(--md-sys-typescale-label-small-weight, var(--md-ref-typeface-weight-medium, 500));line-height:var(--md-sys-typescale-label-small-line-height, 1rem)}[name=supporting-text]{color:var(--md-sys-color-on-surface-variant, #49454f);font-family:var(--md-sys-typescale-body-medium-font, var(--md-ref-typeface-plain, Roboto));font-size:var(--md-sys-typescale-body-medium-size, 0.875rem);font-weight:var(--md-sys-typescale-body-medium-weight, var(--md-ref-typeface-weight-regular, 400));line-height:var(--md-sys-typescale-body-medium-line-height, 1.25rem)}[name=trailing-supporting-text]{color:var(--md-sys-color-on-surface-variant, #49454f);font-family:var(--md-sys-typescale-label-small-font, var(--md-ref-typeface-plain, Roboto));font-size:var(--md-sys-typescale-label-small-size, 0.6875rem);font-weight:var(--md-sys-typescale-label-small-weight, var(--md-ref-typeface-weight-medium, 500));line-height:var(--md-sys-typescale-label-small-line-height, 1rem)}[name=container]::slotted(*){inset:0;position:absolute}.default-slot{display:inline}.default-slot,.text ::slotted(*){overflow:hidden;text-overflow:ellipsis}.text{display:flex;flex:1;flex-direction:column;overflow:hidden}
`;let Mr=class extends fo{};Mr.styles=[Wa];Mr=c([B("md-item")],Mr);class ja{constructor(e,t){this.host=e,this.internalTypeaheadText=null,this.onClick=()=>{this.host.keepOpen||this.host.dispatchEvent(Ko(this.host,{kind:Pr.CLICK_SELECTION}))},this.onKeydown=r=>{if(this.host.href&&r.code==="Enter"){const n=this.getInteractiveElement();n instanceof HTMLAnchorElement&&n.click()}if(r.defaultPrevented)return;const i=r.code;this.host.keepOpen&&i!=="Escape"||Oi(i)&&(r.preventDefault(),this.host.dispatchEvent(Ko(this.host,{kind:Pr.KEYDOWN,key:i})))},this.getHeadlineElements=t.getHeadlineElements,this.getSupportingTextElements=t.getSupportingTextElements,this.getDefaultElements=t.getDefaultElements,this.getInteractiveElement=t.getInteractiveElement,this.host.addController(this)}get typeaheadText(){if(this.internalTypeaheadText!==null)return this.internalTypeaheadText;const e=this.getHeadlineElements(),t=[];return e.forEach(r=>{r.textContent&&r.textContent.trim()&&t.push(r.textContent.trim())}),t.length===0&&this.getDefaultElements().forEach(r=>{r.textContent&&r.textContent.trim()&&t.push(r.textContent.trim())}),t.length===0&&this.getSupportingTextElements().forEach(r=>{r.textContent&&r.textContent.trim()&&t.push(r.textContent.trim())}),t.join(" ")}get tagName(){switch(this.host.type){case"link":return"a";case"button":return"button";default:case"menuitem":case"option":return"li"}}get role(){return this.host.type==="option"?"option":"menuitem"}hostConnected(){this.host.toggleAttribute("md-menu-item",!0)}hostUpdate(){this.host.href&&(this.host.type="link")}setTypeaheadText(e){this.internalTypeaheadText=e}}const Ka=Ce(S);class G extends Ka{constructor(){super(...arguments),this.disabled=!1,this.type="menuitem",this.href="",this.target="",this.keepOpen=!1,this.selected=!1,this.menuItemController=new ja(this,{getHeadlineElements:()=>this.headlineElements,getSupportingTextElements:()=>this.supportingTextElements,getDefaultElements:()=>this.defaultElements,getInteractiveElement:()=>this.listItemRoot})}get typeaheadText(){return this.menuItemController.typeaheadText}set typeaheadText(e){this.menuItemController.setTypeaheadText(e)}render(){return this.renderListItem(x`
      <md-item>
        <div slot="container">
          ${this.renderRipple()} ${this.renderFocusRing()}
        </div>
        <slot name="start" slot="start"></slot>
        <slot name="end" slot="end"></slot>
        ${this.renderBody()}
      </md-item>
    `)}renderListItem(e){const t=this.type==="link";let r;switch(this.menuItemController.tagName){case"a":r=ke`a`;break;case"button":r=ke`button`;break;default:case"li":r=ke`li`;break}const i=t&&this.target?this.target:f;return po`
      <${r}
        id="item"
        tabindex=${this.disabled&&!t?-1:0}
        role=${this.menuItemController.role}
        aria-label=${this.ariaLabel||f}
        aria-selected=${this.ariaSelected||f}
        aria-checked=${this.ariaChecked||f}
        aria-expanded=${this.ariaExpanded||f}
        aria-haspopup=${this.ariaHasPopup||f}
        class="list-item ${J(this.getRenderClasses())}"
        href=${this.href||f}
        target=${i}
        @click=${this.menuItemController.onClick}
        @keydown=${this.menuItemController.onKeydown}
      >${e}</${r}>
    `}renderRipple(){return x` <md-ripple
      part="ripple"
      for="item"
      ?disabled=${this.disabled}></md-ripple>`}renderFocusRing(){return x` <md-focus-ring
      part="focus-ring"
      for="item"
      inward></md-focus-ring>`}getRenderClasses(){return{disabled:this.disabled,selected:this.selected}}renderBody(){return x`
      <slot></slot>
      <slot name="overline" slot="overline"></slot>
      <slot name="headline" slot="headline"></slot>
      <slot name="supporting-text" slot="supporting-text"></slot>
      <slot
        name="trailing-supporting-text"
        slot="trailing-supporting-text"></slot>
    `}focus(){this.listItemRoot?.focus()}}G.shadowRootOptions={...S.shadowRootOptions,delegatesFocus:!0};c([h({type:Boolean,reflect:!0})],G.prototype,"disabled",void 0);c([h()],G.prototype,"type",void 0);c([h()],G.prototype,"href",void 0);c([h()],G.prototype,"target",void 0);c([h({type:Boolean,attribute:"keep-open"})],G.prototype,"keepOpen",void 0);c([h({type:Boolean})],G.prototype,"selected",void 0);c([L(".list-item")],G.prototype,"listItemRoot",void 0);c([fe({slot:"headline"})],G.prototype,"headlineElements",void 0);c([fe({slot:"supporting-text"})],G.prototype,"supportingTextElements",void 0);c([kn({slot:""})],G.prototype,"defaultElements",void 0);c([h({attribute:"typeahead-text"})],G.prototype,"typeaheadText",null);const Ya=C`:host{display:flex;--md-ripple-hover-color: var(--md-menu-item-hover-state-layer-color, var(--md-sys-color-on-surface, #1d1b20));--md-ripple-hover-opacity: var(--md-menu-item-hover-state-layer-opacity, 0.08);--md-ripple-pressed-color: var(--md-menu-item-pressed-state-layer-color, var(--md-sys-color-on-surface, #1d1b20));--md-ripple-pressed-opacity: var(--md-menu-item-pressed-state-layer-opacity, 0.12)}:host([disabled]){opacity:var(--md-menu-item-disabled-opacity, 0.3);pointer-events:none}md-focus-ring{z-index:1;--md-focus-ring-shape: 8px}a,button,li{background:none;border:none;padding:0;margin:0;text-align:unset;text-decoration:none}.list-item{border-radius:inherit;display:flex;flex:1;max-width:inherit;min-width:inherit;outline:none;-webkit-tap-highlight-color:rgba(0,0,0,0)}.list-item:not(.disabled){cursor:pointer}[slot=container]{pointer-events:none}md-ripple{border-radius:inherit}md-item{border-radius:inherit;flex:1;color:var(--md-menu-item-label-text-color, var(--md-sys-color-on-surface, #1d1b20));font-family:var(--md-menu-item-label-text-font, var(--md-sys-typescale-body-large-font, var(--md-ref-typeface-plain, Roboto)));font-size:var(--md-menu-item-label-text-size, var(--md-sys-typescale-body-large-size, 1rem));line-height:var(--md-menu-item-label-text-line-height, var(--md-sys-typescale-body-large-line-height, 1.5rem));font-weight:var(--md-menu-item-label-text-weight, var(--md-sys-typescale-body-large-weight, var(--md-ref-typeface-weight-regular, 400)));min-height:var(--md-menu-item-one-line-container-height, 56px);padding-top:var(--md-menu-item-top-space, 12px);padding-bottom:var(--md-menu-item-bottom-space, 12px);padding-inline-start:var(--md-menu-item-leading-space, 16px);padding-inline-end:var(--md-menu-item-trailing-space, 16px)}md-item[multiline]{min-height:var(--md-menu-item-two-line-container-height, 72px)}[slot=supporting-text]{color:var(--md-menu-item-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));font-family:var(--md-menu-item-supporting-text-font, var(--md-sys-typescale-body-medium-font, var(--md-ref-typeface-plain, Roboto)));font-size:var(--md-menu-item-supporting-text-size, var(--md-sys-typescale-body-medium-size, 0.875rem));line-height:var(--md-menu-item-supporting-text-line-height, var(--md-sys-typescale-body-medium-line-height, 1.25rem));font-weight:var(--md-menu-item-supporting-text-weight, var(--md-sys-typescale-body-medium-weight, var(--md-ref-typeface-weight-regular, 400)))}[slot=trailing-supporting-text]{color:var(--md-menu-item-trailing-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));font-family:var(--md-menu-item-trailing-supporting-text-font, var(--md-sys-typescale-label-small-font, var(--md-ref-typeface-plain, Roboto)));font-size:var(--md-menu-item-trailing-supporting-text-size, var(--md-sys-typescale-label-small-size, 0.6875rem));line-height:var(--md-menu-item-trailing-supporting-text-line-height, var(--md-sys-typescale-label-small-line-height, 1rem));font-weight:var(--md-menu-item-trailing-supporting-text-weight, var(--md-sys-typescale-label-small-weight, var(--md-ref-typeface-weight-medium, 500)))}:is([slot=start],[slot=end])::slotted(*){fill:currentColor}[slot=start]{color:var(--md-menu-item-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f))}[slot=end]{color:var(--md-menu-item-trailing-icon-color, var(--md-sys-color-on-surface-variant, #49454f))}.list-item{background-color:var(--md-menu-item-container-color, transparent)}.list-item.selected{background-color:var(--md-menu-item-selected-container-color, var(--md-sys-color-secondary-container, #e8def8))}.selected:not(.disabled) ::slotted(*){color:var(--md-menu-item-selected-label-text-color, var(--md-sys-color-on-secondary-container, #1d192b))}@media(forced-colors: active){:host([disabled]),:host([disabled]) slot{color:GrayText;opacity:1}.list-item{position:relative}.list-item.selected::before{content:"";position:absolute;inset:0;box-sizing:border-box;border-radius:inherit;pointer-events:none;border:3px double CanvasText}}
`;let Dr=class extends G{};Dr.styles=[Ya];Dr=c([B("md-menu-item")],Dr);class ye extends S{get item(){return this.items[0]??null}get menu(){return this.menus[0]??null}constructor(){super(),this.anchorCorner=Pt.START_END,this.menuCorner=Pt.START_START,this.hoverOpenDelay=400,this.hoverCloseDelay=400,this.isSubMenu=!0,this.previousOpenTimeout=0,this.previousCloseTimeout=0,this.onMouseenter=()=>{clearTimeout(this.previousOpenTimeout),clearTimeout(this.previousCloseTimeout),!this.menu?.open&&(this.hoverOpenDelay?this.previousOpenTimeout=setTimeout(()=>{this.show()},this.hoverOpenDelay):this.show())},this.onMouseleave=()=>{clearTimeout(this.previousCloseTimeout),clearTimeout(this.previousOpenTimeout),this.hoverCloseDelay?this.previousCloseTimeout=setTimeout(()=>{this.close()},this.hoverCloseDelay):this.close()},this.addEventListener("mouseenter",this.onMouseenter),this.addEventListener("mouseleave",this.onMouseleave)}render(){return x`
      <slot
        name="item"
        @click=${this.onClick}
        @keydown=${this.onKeydown}
        @slotchange=${this.onSlotchange}>
      </slot>
      <slot
        name="menu"
        @keydown=${this.onSubMenuKeydown}
        @close-menu=${this.onCloseSubmenu}
        @slotchange=${this.onSlotchange}>
      </slot>
    `}firstUpdated(){this.onSlotchange()}async show(){const e=this.menu;if(!e||e.open)return;e.addEventListener("closed",()=>{this.item.ariaExpanded="false",this.dispatchEvent(nr()),this.dispatchEvent(ft()),e.ariaHidden="true"},{once:!0}),e.positioning==="document"&&(e.positioning="absolute"),e.quick=!0,e.hasOverflow=!0,e.anchorCorner=this.anchorCorner,e.menuCorner=this.menuCorner,e.anchorElement=this.item,e.defaultFocus="first-item",e.removeAttribute("aria-hidden"),e.skipRestoreFocus=!1;const t=e.open;if(e.show(),this.item.ariaExpanded="true",this.item.ariaHasPopup="menu",e.id&&this.item.setAttribute("aria-controls",e.id),this.dispatchEvent(ft()),this.dispatchEvent(Ma()),this.item.selected=!0,!t){let r=n=>{};const i=new Promise(n=>{r=n});e.addEventListener("opened",r,{once:!0}),await i}}async close(){const e=this.menu;if(!e||!e.open)return;this.dispatchEvent(nr()),e.quick=!0,e.close(),this.dispatchEvent(ft());let t=i=>{};const r=new Promise(i=>{t=i});e.addEventListener("closed",t,{once:!0}),await r}onSlotchange(){if(!this.item)return;this.item.ariaExpanded="false",this.item.ariaHasPopup="menu",this.menu?.id&&this.item.setAttribute("aria-controls",this.menu.id),this.item.keepOpen=!0;const e=this.menu;e&&(e.isSubmenu=!0,e.ariaHidden="true")}onClick(){this.show()}async onKeydown(e){const t=this.isSubmenuOpenKey(e.code);if(e.defaultPrevented)return;const r=t&&(ve.LEFT===e.code||ve.RIGHT===e.code);if((e.code===Ze.SPACE||r)&&(e.preventDefault(),r&&e.stopPropagation()),!t)return;const i=this.menu;if(!i)return;const n=i.items,a=Kt(n);if(a){await this.show(),a.tabIndex=0,a.focus();return}}onCloseSubmenu(e){const{itemPath:t,reason:r}=e.detail;if(t.push(this.item),this.dispatchEvent(nr()),r.kind===Pr.KEYDOWN&&r.key===zr.ESCAPE){e.stopPropagation(),this.item.dispatchEvent(Pa());return}this.dispatchEvent(ft())}async onSubMenuKeydown(e){if(e.defaultPrevented)return;const{close:t,keyCode:r}=this.isSubmenuCloseKey(e.code);t&&(e.preventDefault(),(r===ve.LEFT||r===ve.RIGHT)&&e.stopPropagation(),await this.close(),Ra(this.menu.items),this.item?.focus(),this.item.tabIndex=0,this.item.focus())}isSubmenuOpenKey(e){const r=getComputedStyle(this).direction==="rtl"?ve.LEFT:ve.RIGHT;switch(e){case r:case Ze.SPACE:case Ze.ENTER:return!0;default:return!1}}isSubmenuCloseKey(e){const r=getComputedStyle(this).direction==="rtl"?ve.RIGHT:ve.LEFT;switch(e){case r:case zr.ESCAPE:return{close:!0,keyCode:e};default:return{close:!1}}}}c([h({attribute:"anchor-corner"})],ye.prototype,"anchorCorner",void 0);c([h({attribute:"menu-corner"})],ye.prototype,"menuCorner",void 0);c([h({type:Number,attribute:"hover-open-delay"})],ye.prototype,"hoverOpenDelay",void 0);c([h({type:Number,attribute:"hover-close-delay"})],ye.prototype,"hoverCloseDelay",void 0);c([h({type:Boolean,reflect:!0,attribute:"md-sub-menu"})],ye.prototype,"isSubMenu",void 0);c([fe({slot:"item",flatten:!0})],ye.prototype,"items",void 0);c([fe({slot:"menu",flatten:!0})],ye.prototype,"menus",void 0);const Ga=C`:host{position:relative;display:flex;flex-direction:column}
`;let Nr=class extends ye{};Nr.styles=[Ga];Nr=c([B("md-sub-menu")],Nr);const vt=Symbol("isFocusable"),ar=Symbol("privateIsFocusable"),gt=Symbol("externalTabIndex"),bt=Symbol("isUpdatingTabIndex"),yt=Symbol("updateTabIndex");function Xa(o){var e,t,r;class i extends o{constructor(){super(...arguments),this[e]=!0,this[t]=null,this[r]=!1}get[vt](){return this[ar]}set[vt](a){this[vt]!==a&&(this[ar]=a,this[yt]())}connectedCallback(){super.connectedCallback(),this[yt]()}attributeChangedCallback(a,s,l){if(a!=="tabindex"){super.attributeChangedCallback(a,s,l);return}if(this.requestUpdate("tabIndex",Number(s??-1)),!this[bt]){if(!this.hasAttribute("tabindex")){this[gt]=null,this[yt]();return}this[gt]=this.tabIndex}}[(e=ar,t=gt,r=bt,yt)](){const a=this[vt]?0:-1,s=this[gt]??a;this[bt]=!0,this.tabIndex=s,this[bt]=!1}}return c([h({noAccessor:!0})],i.prototype,"tabIndex",void 0),i}class Za extends ho{computeValidity(e){this.radioElement||(this.radioElement=document.createElement("input"),this.radioElement.type="radio",this.radioElement.name="group");let t=!1,r=!1;for(const{checked:i,required:n}of e)n&&(t=!0),i&&(r=!0);return this.radioElement.checked=r,this.radioElement.required=t,{validity:{valueMissing:t&&!r},validationMessage:this.radioElement.validationMessage}}equals(e,t){if(e.length!==t.length)return!1;for(let r=0;r<e.length;r++){const i=e[r],n=t[r];if(i.checked!==n.checked||i.required!==n.required)return!1}return!0}copy(e){return e.map(({checked:t,required:r})=>({checked:t,required:r}))}}class Qa{get controls(){const e=this.host.getAttribute("name");return!e||!this.root||!this.host.isConnected?[this.host]:Array.from(this.root.querySelectorAll(`[name="${e}"]`))}constructor(e){this.host=e,this.focused=!1,this.root=null,this.handleFocusIn=()=>{this.focused=!0,this.updateTabIndices()},this.handleFocusOut=()=>{this.focused=!1,this.updateTabIndices()},this.handleKeyDown=t=>{const r=t.key==="ArrowDown",i=t.key==="ArrowUp",n=t.key==="ArrowLeft",a=t.key==="ArrowRight";if(!n&&!a&&!r&&!i)return;const s=this.controls;if(!s.length)return;t.preventDefault();const u=getComputedStyle(this.host).direction==="rtl"?n||r:a||r,d=s.indexOf(this.host);let p=u?d+1:d-1;for(;p!==d;){p>=s.length?p=0:p<0&&(p=s.length-1);const m=s[p];if(m.hasAttribute("disabled")){u?p++:p--;continue}for(const v of s)v!==m&&(v.checked=!1,v.tabIndex=-1,v.blur());m.checked=!0,m.tabIndex=0,m.focus(),m.dispatchEvent(new Event("change",{bubbles:!0}));break}}}hostConnected(){this.host.addEventListener("keydown",this.handleKeyDown),this.host.addEventListener("focusin",this.handleFocusIn),this.host.addEventListener("focusout",this.handleFocusOut),queueMicrotask(()=>{this.root=this.host.getRootNode(),this.host.checked&&this.uncheckSiblings(),this.updateTabIndices()})}hostDisconnected(){this.host.removeEventListener("keydown",this.handleKeyDown),this.host.removeEventListener("focusin",this.handleFocusIn),this.host.removeEventListener("focusout",this.handleFocusOut),queueMicrotask(()=>{this.updateTabIndices(),this.root=null})}handleCheckedChange(){this.host.checked&&(this.uncheckSiblings(),this.updateTabIndices())}uncheckSiblings(){for(const e of this.controls)e!==this.host&&(e.checked=!1)}updateTabIndices(){const e=this.controls,t=e.find(r=>r.checked);if(t||this.focused){const r=t||this.host;r.tabIndex=0;for(const i of e)i!==r&&(i.tabIndex=-1);return}for(const r of e)r.tabIndex=0}}var Go;const sr=Symbol("checked");let Ja=0;const es=co(uo(st(Xa(S))));class ct extends es{get checked(){return this[sr]}set checked(e){const t=this.checked;t!==e&&(this[sr]=e,this.requestUpdate("checked",t),this.selectionController.handleCheckedChange())}constructor(){super(),this.maskId=`cutout${++Ja}`,this[Go]=!1,this.required=!1,this.value="on",this.selectionController=new Qa(this),this.addController(this.selectionController),this[H].role="radio",this.addEventListener("click",this.handleClick.bind(this)),this.addEventListener("keydown",this.handleKeydown.bind(this))}render(){const e={checked:this.checked};return x`
      <div class="container ${J(e)}" aria-hidden="true">
        <md-ripple
          part="ripple"
          .control=${this}
          ?disabled=${this.disabled}></md-ripple>
        <md-focus-ring part="focus-ring" .control=${this}></md-focus-ring>
        <svg class="icon" viewBox="0 0 20 20">
          <mask id="${this.maskId}">
            <rect width="100%" height="100%" fill="white" />
            <circle cx="10" cy="10" r="8" fill="black" />
          </mask>
          <circle
            class="outer circle"
            cx="10"
            cy="10"
            r="10"
            mask="url(#${this.maskId})" />
          <circle class="inner circle" cx="10" cy="10" r="5" />
        </svg>

        <div class="touch-target"></div>
      </div>
    `}updated(){this[H].ariaChecked=String(this.checked)}async handleClick(e){this.disabled||(await 0,!e.defaultPrevented&&(ao(e)&&this.focus(),this.checked=!0,this.dispatchEvent(new Event("change",{bubbles:!0})),this.dispatchEvent(new InputEvent("input",{bubbles:!0,composed:!0}))))}async handleKeydown(e){await 0,!(e.key!==" "||e.defaultPrevented)&&this.click()}[(Go=sr,ze)](){return this.checked?this.value:null}[Ot](){return String(this.checked)}formResetCallback(){this.checked=this.hasAttribute("checked")}formStateRestoreCallback(e){this.checked=e==="true"}[rt](){return new Za(()=>this.selectionController?this.selectionController.controls:[this])}[ot](){return this.container}}c([h({type:Boolean})],ct.prototype,"checked",null);c([h({type:Boolean})],ct.prototype,"required",void 0);c([h()],ct.prototype,"value",void 0);c([L(".container")],ct.prototype,"container",void 0);const ts=C`@layer{:host{display:inline-flex;height:var(--md-radio-icon-size, 20px);outline:none;position:relative;vertical-align:top;width:var(--md-radio-icon-size, 20px);-webkit-tap-highlight-color:rgba(0,0,0,0);cursor:pointer;--md-ripple-hover-color: var(--md-radio-hover-state-layer-color, var(--md-sys-color-on-surface, #1d1b20));--md-ripple-hover-opacity: var(--md-radio-hover-state-layer-opacity, 0.08);--md-ripple-pressed-color: var(--md-radio-pressed-state-layer-color, var(--md-sys-color-primary, #6750a4));--md-ripple-pressed-opacity: var(--md-radio-pressed-state-layer-opacity, 0.12)}:host([disabled]){cursor:default}:host([touch-target=wrapper]){margin:max(0px,(48px - var(--md-radio-icon-size, 20px))/2)}.container{display:flex;height:100%;place-content:center;place-items:center;width:100%}md-focus-ring{height:44px;inset:unset;width:44px}.checked{--md-ripple-hover-color: var(--md-radio-selected-hover-state-layer-color, var(--md-sys-color-primary, #6750a4));--md-ripple-hover-opacity: var(--md-radio-selected-hover-state-layer-opacity, 0.08);--md-ripple-pressed-color: var(--md-radio-selected-pressed-state-layer-color, var(--md-sys-color-on-surface, #1d1b20));--md-ripple-pressed-opacity: var(--md-radio-selected-pressed-state-layer-opacity, 0.12)}.touch-target{height:48px;position:absolute;width:48px}:host([touch-target=none]) .touch-target{display:none}md-ripple{border-radius:50%;height:var(--md-radio-state-layer-size, 40px);inset:unset;width:var(--md-radio-state-layer-size, 40px)}.icon{fill:var(--md-radio-icon-color, var(--md-sys-color-on-surface-variant, #49454f));inset:0;position:absolute}.outer.circle{transition:fill 50ms linear}.inner.circle{opacity:0;transform-origin:center;transition:opacity 50ms linear}.checked .icon{fill:var(--md-radio-selected-icon-color, var(--md-sys-color-primary, #6750a4))}.checked .inner.circle{animation:inner-circle-grow 300ms cubic-bezier(0.05, 0.7, 0.1, 1);opacity:1}@keyframes inner-circle-grow{from{transform:scale(0)}to{transform:scale(1)}}:host([disabled]) .circle{animation-duration:0s;transition-duration:0s}:host(:hover) .icon{fill:var(--md-radio-hover-icon-color, var(--md-sys-color-on-surface, #1d1b20))}:host(:focus-within) .icon{fill:var(--md-radio-focus-icon-color, var(--md-sys-color-on-surface, #1d1b20))}:host(:active) .icon{fill:var(--md-radio-pressed-icon-color, var(--md-sys-color-on-surface, #1d1b20))}:host([disabled]) .icon{fill:var(--md-radio-disabled-unselected-icon-color, var(--md-sys-color-on-surface, #1d1b20));opacity:var(--md-radio-disabled-unselected-icon-opacity, 0.38)}:host(:hover) .checked .icon{fill:var(--md-radio-selected-hover-icon-color, var(--md-sys-color-primary, #6750a4))}:host(:focus-within) .checked .icon{fill:var(--md-radio-selected-focus-icon-color, var(--md-sys-color-primary, #6750a4))}:host(:active) .checked .icon{fill:var(--md-radio-selected-pressed-icon-color, var(--md-sys-color-primary, #6750a4))}:host([disabled]) .checked .icon{fill:var(--md-radio-disabled-selected-icon-color, var(--md-sys-color-on-surface, #1d1b20));opacity:var(--md-radio-disabled-selected-icon-opacity, 0.38)}}@layer hcm{@media(forced-colors: active){.icon{fill:CanvasText}:host([disabled]) .icon{fill:GrayText;opacity:1}}}
`;let Fr=class extends ct{};Fr.styles=[ts];Fr=c([B("md-radio")],Fr);class P extends S{constructor(){super(...arguments),this.disabled=!1,this.error=!1,this.focused=!1,this.label="",this.noAsterisk=!1,this.populated=!1,this.required=!1,this.resizable=!1,this.supportingText="",this.errorText="",this.count=-1,this.max=-1,this.hasStart=!1,this.hasEnd=!1,this.isAnimating=!1,this.refreshErrorAlert=!1,this.disableTransitions=!1}get counterText(){const e=this.count??-1,t=this.max??-1;return e<0||t<=0?"":`${e} / ${t}`}get supportingOrErrorText(){return this.error&&this.errorText?this.errorText:this.supportingText}reannounceError(){this.refreshErrorAlert=!0}update(e){e.has("disabled")&&e.get("disabled")!==void 0&&(this.disableTransitions=!0),this.disabled&&this.focused&&(e.set("focused",!0),this.focused=!1),this.animateLabelIfNeeded({wasFocused:e.get("focused"),wasPopulated:e.get("populated")}),super.update(e)}render(){const e=this.renderLabel(!0),t=this.renderLabel(!1),r=this.renderOutline?.(e),i={disabled:this.disabled,"disable-transitions":this.disableTransitions,error:this.error&&!this.disabled,focused:this.focused,"with-start":this.hasStart,"with-end":this.hasEnd,populated:this.populated,resizable:this.resizable,required:this.required,"no-label":!this.label};return x`
      <div class="field ${J(i)}">
        <div class="container-overflow">
          ${this.renderBackground?.()}
          <slot name="container"></slot>
          ${this.renderStateLayer?.()} ${this.renderIndicator?.()} ${r}
          <div class="container">
            <div class="start">
              <slot name="start"></slot>
            </div>
            <div class="middle">
              <div class="label-wrapper">
                ${t} ${r?f:e}
              </div>
              <div class="content">
                <slot></slot>
              </div>
            </div>
            <div class="end">
              <slot name="end"></slot>
            </div>
          </div>
        </div>
        ${this.renderSupportingText()}
      </div>
    `}updated(e){(e.has("supportingText")||e.has("errorText")||e.has("count")||e.has("max"))&&this.updateSlottedAriaDescribedBy(),this.refreshErrorAlert&&requestAnimationFrame(()=>{this.refreshErrorAlert=!1}),this.disableTransitions&&requestAnimationFrame(()=>{this.disableTransitions=!1})}renderSupportingText(){const{supportingOrErrorText:e,counterText:t}=this;if(!e&&!t)return f;const r=x`<span>${e}</span>`,i=t?x`<span class="counter">${t}</span>`:f,a=this.error&&this.errorText&&!this.refreshErrorAlert?"alert":f;return x`
      <div class="supporting-text" role=${a}>${r}${i}</div>
      <slot
        name="aria-describedby"
        @slotchange=${this.updateSlottedAriaDescribedBy}></slot>
    `}updateSlottedAriaDescribedBy(){for(const e of this.slottedAriaDescribedBy)yi(x`${this.supportingOrErrorText} ${this.counterText}`,e),e.setAttribute("hidden","")}renderLabel(e){if(!this.label)return f;let t;e?t=this.focused||this.populated||this.isAnimating:t=!this.focused&&!this.populated&&!this.isAnimating;const r={hidden:!t,floating:e,resting:!e},i=`${this.label}${this.required&&!this.noAsterisk?"*":""}`;return x`
      <span class="label ${J(r)}" aria-hidden=${!t}
        >${i}</span
      >
    `}animateLabelIfNeeded({wasFocused:e,wasPopulated:t}){if(!this.label)return;e??=this.focused,t??=this.populated;const r=e||t,i=this.focused||this.populated;r!==i&&(this.isAnimating=!0,this.labelAnimation?.cancel(),this.labelAnimation=this.floatingLabelEl?.animate(this.getLabelKeyframes(),{duration:150,easing:ae.STANDARD}),this.labelAnimation?.addEventListener("finish",()=>{this.isAnimating=!1}))}getLabelKeyframes(){const{floatingLabelEl:e,restingLabelEl:t}=this;if(!e||!t)return[];const{x:r,y:i,height:n}=e.getBoundingClientRect(),{x:a,y:s,height:l}=t.getBoundingClientRect(),u=e.scrollWidth,d=t.scrollWidth,p=d/u,m=a-r,v=s-i+Math.round((l-n*p)/2),g=`translateX(${m}px) translateY(${v}px) scale(${p})`,b="translateX(0) translateY(0) scale(1)",A=t.clientWidth,E=d>A?`${A/p}px`:"";return this.focused||this.populated?[{transform:g,width:E},{transform:b,width:E}]:[{transform:b,width:E},{transform:g,width:E}]}getSurfacePositionClientRect(){return this.containerEl.getBoundingClientRect()}}c([h({type:Boolean})],P.prototype,"disabled",void 0);c([h({type:Boolean})],P.prototype,"error",void 0);c([h({type:Boolean})],P.prototype,"focused",void 0);c([h()],P.prototype,"label",void 0);c([h({type:Boolean,attribute:"no-asterisk"})],P.prototype,"noAsterisk",void 0);c([h({type:Boolean})],P.prototype,"populated",void 0);c([h({type:Boolean})],P.prototype,"required",void 0);c([h({type:Boolean})],P.prototype,"resizable",void 0);c([h({attribute:"supporting-text"})],P.prototype,"supportingText",void 0);c([h({attribute:"error-text"})],P.prototype,"errorText",void 0);c([h({type:Number})],P.prototype,"count",void 0);c([h({type:Number})],P.prototype,"max",void 0);c([h({type:Boolean,attribute:"has-start"})],P.prototype,"hasStart",void 0);c([h({type:Boolean,attribute:"has-end"})],P.prototype,"hasEnd",void 0);c([fe({slot:"aria-describedby"})],P.prototype,"slottedAriaDescribedBy",void 0);c([F()],P.prototype,"isAnimating",void 0);c([F()],P.prototype,"refreshErrorAlert",void 0);c([F()],P.prototype,"disableTransitions",void 0);c([L(".label.floating")],P.prototype,"floatingLabelEl",void 0);c([L(".label.resting")],P.prototype,"restingLabelEl",void 0);c([L(".container")],P.prototype,"containerEl",void 0);class rs extends P{renderOutline(e){return x`
      <div class="outline">
        <div class="outline-start"></div>
        <div class="outline-notch">
          <div class="outline-panel-inactive"></div>
          <div class="outline-panel-active"></div>
          <div class="outline-label">${e}</div>
        </div>
        <div class="outline-end"></div>
      </div>
    `}}const os=C`@layer styles{:host{--_bottom-space: var(--md-outlined-field-bottom-space, 16px);--_content-color: var(--md-outlined-field-content-color, var(--md-sys-color-on-surface, #1d1b20));--_content-font: var(--md-outlined-field-content-font, var(--md-sys-typescale-body-large-font, var(--md-ref-typeface-plain, Roboto)));--_content-line-height: var(--md-outlined-field-content-line-height, var(--md-sys-typescale-body-large-line-height, 1.5rem));--_content-size: var(--md-outlined-field-content-size, var(--md-sys-typescale-body-large-size, 1rem));--_content-space: var(--md-outlined-field-content-space, 16px);--_content-weight: var(--md-outlined-field-content-weight, var(--md-sys-typescale-body-large-weight, var(--md-ref-typeface-weight-regular, 400)));--_disabled-content-color: var(--md-outlined-field-disabled-content-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-content-opacity: var(--md-outlined-field-disabled-content-opacity, 0.38);--_disabled-label-text-color: var(--md-outlined-field-disabled-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-label-text-opacity: var(--md-outlined-field-disabled-label-text-opacity, 0.38);--_disabled-leading-content-color: var(--md-outlined-field-disabled-leading-content-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-leading-content-opacity: var(--md-outlined-field-disabled-leading-content-opacity, 0.38);--_disabled-outline-color: var(--md-outlined-field-disabled-outline-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-outline-opacity: var(--md-outlined-field-disabled-outline-opacity, 0.12);--_disabled-outline-width: var(--md-outlined-field-disabled-outline-width, 1px);--_disabled-supporting-text-color: var(--md-outlined-field-disabled-supporting-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-supporting-text-opacity: var(--md-outlined-field-disabled-supporting-text-opacity, 0.38);--_disabled-trailing-content-color: var(--md-outlined-field-disabled-trailing-content-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-trailing-content-opacity: var(--md-outlined-field-disabled-trailing-content-opacity, 0.38);--_error-content-color: var(--md-outlined-field-error-content-color, var(--md-sys-color-on-surface, #1d1b20));--_error-focus-content-color: var(--md-outlined-field-error-focus-content-color, var(--md-sys-color-on-surface, #1d1b20));--_error-focus-label-text-color: var(--md-outlined-field-error-focus-label-text-color, var(--md-sys-color-error, #b3261e));--_error-focus-leading-content-color: var(--md-outlined-field-error-focus-leading-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_error-focus-outline-color: var(--md-outlined-field-error-focus-outline-color, var(--md-sys-color-error, #b3261e));--_error-focus-supporting-text-color: var(--md-outlined-field-error-focus-supporting-text-color, var(--md-sys-color-error, #b3261e));--_error-focus-trailing-content-color: var(--md-outlined-field-error-focus-trailing-content-color, var(--md-sys-color-error, #b3261e));--_error-hover-content-color: var(--md-outlined-field-error-hover-content-color, var(--md-sys-color-on-surface, #1d1b20));--_error-hover-label-text-color: var(--md-outlined-field-error-hover-label-text-color, var(--md-sys-color-on-error-container, #410e0b));--_error-hover-leading-content-color: var(--md-outlined-field-error-hover-leading-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_error-hover-outline-color: var(--md-outlined-field-error-hover-outline-color, var(--md-sys-color-on-error-container, #410e0b));--_error-hover-supporting-text-color: var(--md-outlined-field-error-hover-supporting-text-color, var(--md-sys-color-error, #b3261e));--_error-hover-trailing-content-color: var(--md-outlined-field-error-hover-trailing-content-color, var(--md-sys-color-on-error-container, #410e0b));--_error-label-text-color: var(--md-outlined-field-error-label-text-color, var(--md-sys-color-error, #b3261e));--_error-leading-content-color: var(--md-outlined-field-error-leading-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_error-outline-color: var(--md-outlined-field-error-outline-color, var(--md-sys-color-error, #b3261e));--_error-supporting-text-color: var(--md-outlined-field-error-supporting-text-color, var(--md-sys-color-error, #b3261e));--_error-trailing-content-color: var(--md-outlined-field-error-trailing-content-color, var(--md-sys-color-error, #b3261e));--_focus-content-color: var(--md-outlined-field-focus-content-color, var(--md-sys-color-on-surface, #1d1b20));--_focus-label-text-color: var(--md-outlined-field-focus-label-text-color, var(--md-sys-color-primary, #6750a4));--_focus-leading-content-color: var(--md-outlined-field-focus-leading-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_focus-outline-color: var(--md-outlined-field-focus-outline-color, var(--md-sys-color-primary, #6750a4));--_focus-outline-width: var(--md-outlined-field-focus-outline-width, 3px);--_focus-supporting-text-color: var(--md-outlined-field-focus-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_focus-trailing-content-color: var(--md-outlined-field-focus-trailing-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-content-color: var(--md-outlined-field-hover-content-color, var(--md-sys-color-on-surface, #1d1b20));--_hover-label-text-color: var(--md-outlined-field-hover-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_hover-leading-content-color: var(--md-outlined-field-hover-leading-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-outline-color: var(--md-outlined-field-hover-outline-color, var(--md-sys-color-on-surface, #1d1b20));--_hover-outline-width: var(--md-outlined-field-hover-outline-width, 1px);--_hover-supporting-text-color: var(--md-outlined-field-hover-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-trailing-content-color: var(--md-outlined-field-hover-trailing-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_label-text-color: var(--md-outlined-field-label-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_label-text-font: var(--md-outlined-field-label-text-font, var(--md-sys-typescale-body-large-font, var(--md-ref-typeface-plain, Roboto)));--_label-text-line-height: var(--md-outlined-field-label-text-line-height, var(--md-sys-typescale-body-large-line-height, 1.5rem));--_label-text-padding-bottom: var(--md-outlined-field-label-text-padding-bottom, 8px);--_label-text-populated-line-height: var(--md-outlined-field-label-text-populated-line-height, var(--md-sys-typescale-body-small-line-height, 1rem));--_label-text-populated-size: var(--md-outlined-field-label-text-populated-size, var(--md-sys-typescale-body-small-size, 0.75rem));--_label-text-size: var(--md-outlined-field-label-text-size, var(--md-sys-typescale-body-large-size, 1rem));--_label-text-weight: var(--md-outlined-field-label-text-weight, var(--md-sys-typescale-body-large-weight, var(--md-ref-typeface-weight-regular, 400)));--_leading-content-color: var(--md-outlined-field-leading-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_leading-space: var(--md-outlined-field-leading-space, 16px);--_outline-color: var(--md-outlined-field-outline-color, var(--md-sys-color-outline, #79747e));--_outline-label-padding: var(--md-outlined-field-outline-label-padding, 4px);--_outline-width: var(--md-outlined-field-outline-width, 1px);--_supporting-text-color: var(--md-outlined-field-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_supporting-text-font: var(--md-outlined-field-supporting-text-font, var(--md-sys-typescale-body-small-font, var(--md-ref-typeface-plain, Roboto)));--_supporting-text-leading-space: var(--md-outlined-field-supporting-text-leading-space, 16px);--_supporting-text-line-height: var(--md-outlined-field-supporting-text-line-height, var(--md-sys-typescale-body-small-line-height, 1rem));--_supporting-text-size: var(--md-outlined-field-supporting-text-size, var(--md-sys-typescale-body-small-size, 0.75rem));--_supporting-text-top-space: var(--md-outlined-field-supporting-text-top-space, 4px);--_supporting-text-trailing-space: var(--md-outlined-field-supporting-text-trailing-space, 16px);--_supporting-text-weight: var(--md-outlined-field-supporting-text-weight, var(--md-sys-typescale-body-small-weight, var(--md-ref-typeface-weight-regular, 400)));--_top-space: var(--md-outlined-field-top-space, 16px);--_trailing-content-color: var(--md-outlined-field-trailing-content-color, var(--md-sys-color-on-surface-variant, #49454f));--_trailing-space: var(--md-outlined-field-trailing-space, 16px);--_with-leading-content-leading-space: var(--md-outlined-field-with-leading-content-leading-space, 12px);--_with-trailing-content-trailing-space: var(--md-outlined-field-with-trailing-content-trailing-space, 12px);--_container-shape-start-start: var(--md-outlined-field-container-shape-start-start, var(--md-outlined-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_container-shape-start-end: var(--md-outlined-field-container-shape-start-end, var(--md-outlined-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_container-shape-end-end: var(--md-outlined-field-container-shape-end-end, var(--md-outlined-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_container-shape-end-start: var(--md-outlined-field-container-shape-end-start, var(--md-outlined-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)))}.outline{border-color:var(--_outline-color);border-radius:inherit;display:flex;pointer-events:none;height:100%;position:absolute;width:100%;z-index:1}.outline-start::before,.outline-start::after,.outline-panel-inactive::before,.outline-panel-inactive::after,.outline-panel-active::before,.outline-panel-active::after,.outline-end::before,.outline-end::after{border:inherit;content:"";inset:0;position:absolute}.outline-start,.outline-end{border:inherit;border-radius:inherit;box-sizing:border-box;position:relative}.outline-start::before,.outline-start::after,.outline-end::before,.outline-end::after{border-bottom-style:solid;border-top-style:solid}.outline-start::after,.outline-end::after{opacity:0;transition:opacity 150ms cubic-bezier(0.2, 0, 0, 1)}.focused .outline-start::after,.focused .outline-end::after{opacity:1}.outline-start::before,.outline-start::after{border-inline-start-style:solid;border-inline-end-style:none;border-start-start-radius:inherit;border-start-end-radius:0;border-end-start-radius:inherit;border-end-end-radius:0;margin-inline-end:var(--_outline-label-padding)}.outline-end{flex-grow:1;margin-inline-start:calc(-1*var(--_outline-label-padding))}.outline-end::before,.outline-end::after{border-inline-start-style:none;border-inline-end-style:solid;border-start-start-radius:0;border-start-end-radius:inherit;border-end-start-radius:0;border-end-end-radius:inherit}.outline-notch{align-items:flex-start;border:inherit;display:flex;margin-inline-start:calc(-1*var(--_outline-label-padding));margin-inline-end:var(--_outline-label-padding);max-width:calc(100% - var(--_leading-space) - var(--_trailing-space));padding:0 var(--_outline-label-padding);position:relative}.no-label .outline-notch{display:none}.outline-panel-inactive,.outline-panel-active{border:inherit;border-bottom-style:solid;inset:0;position:absolute}.outline-panel-inactive::before,.outline-panel-inactive::after,.outline-panel-active::before,.outline-panel-active::after{border-top-style:solid;border-bottom:none;bottom:auto;transform:scaleX(1);transition:transform 150ms cubic-bezier(0.2, 0, 0, 1)}.outline-panel-inactive::before,.outline-panel-active::before{right:50%;transform-origin:top left}.outline-panel-inactive::after,.outline-panel-active::after{left:50%;transform-origin:top right}.populated .outline-panel-inactive::before,.populated .outline-panel-inactive::after,.populated .outline-panel-active::before,.populated .outline-panel-active::after,.focused .outline-panel-inactive::before,.focused .outline-panel-inactive::after,.focused .outline-panel-active::before,.focused .outline-panel-active::after{transform:scaleX(0)}.outline-panel-active{opacity:0;transition:opacity 150ms cubic-bezier(0.2, 0, 0, 1)}.focused .outline-panel-active{opacity:1}.outline-label{display:flex;max-width:100%;transform:translateY(calc(-100% + var(--_label-text-padding-bottom)))}.outline-start,.field:not(.with-start) .content ::slotted(*){padding-inline-start:max(var(--_leading-space),max(var(--_container-shape-start-start),var(--_container-shape-end-start)) + var(--_outline-label-padding))}.field:not(.with-start) .label-wrapper{margin-inline-start:max(var(--_leading-space),max(var(--_container-shape-start-start),var(--_container-shape-end-start)) + var(--_outline-label-padding))}.field:not(.with-end) .content ::slotted(*){padding-inline-end:max(var(--_trailing-space),max(var(--_container-shape-start-end),var(--_container-shape-end-end)))}.field:not(.with-end) .label-wrapper{margin-inline-end:max(var(--_trailing-space),max(var(--_container-shape-start-end),var(--_container-shape-end-end)))}.outline-start::before,.outline-end::before,.outline-panel-inactive,.outline-panel-inactive::before,.outline-panel-inactive::after{border-width:var(--_outline-width)}:hover .outline{border-color:var(--_hover-outline-color);color:var(--_hover-outline-color)}:hover .outline-start::before,:hover .outline-end::before,:hover .outline-panel-inactive,:hover .outline-panel-inactive::before,:hover .outline-panel-inactive::after{border-width:var(--_hover-outline-width)}.focused .outline{border-color:var(--_focus-outline-color);color:var(--_focus-outline-color)}.outline-start::after,.outline-end::after,.outline-panel-active,.outline-panel-active::before,.outline-panel-active::after{border-width:var(--_focus-outline-width)}.disabled .outline{border-color:var(--_disabled-outline-color);color:var(--_disabled-outline-color)}.disabled .outline-start,.disabled .outline-end,.disabled .outline-panel-inactive{opacity:var(--_disabled-outline-opacity)}.disabled .outline-start::before,.disabled .outline-end::before,.disabled .outline-panel-inactive,.disabled .outline-panel-inactive::before,.disabled .outline-panel-inactive::after{border-width:var(--_disabled-outline-width)}.error .outline{border-color:var(--_error-outline-color);color:var(--_error-outline-color)}.error:hover .outline{border-color:var(--_error-hover-outline-color);color:var(--_error-hover-outline-color)}.error.focused .outline{border-color:var(--_error-focus-outline-color);color:var(--_error-focus-outline-color)}.resizable .container{bottom:var(--_focus-outline-width);inset-inline-end:var(--_focus-outline-width);clip-path:inset(var(--_focus-outline-width) 0 0 var(--_focus-outline-width))}.resizable .container>*{top:var(--_focus-outline-width);inset-inline-start:var(--_focus-outline-width)}.resizable .container:dir(rtl){clip-path:inset(var(--_focus-outline-width) var(--_focus-outline-width) 0 0)}}@layer hcm{@media(forced-colors: active){.disabled .outline{border-color:GrayText;color:GrayText}.disabled :is(.outline-start,.outline-end,.outline-panel-inactive){opacity:1}}}
`;const is=C`:host{display:inline-flex;resize:both}.field{display:flex;flex:1;flex-direction:column;writing-mode:horizontal-tb;max-width:100%}.container-overflow{border-start-start-radius:var(--_container-shape-start-start);border-start-end-radius:var(--_container-shape-start-end);border-end-end-radius:var(--_container-shape-end-end);border-end-start-radius:var(--_container-shape-end-start);display:flex;height:100%;position:relative}.container{align-items:center;border-radius:inherit;display:flex;flex:1;max-height:100%;min-height:100%;min-width:min-content;position:relative}.field,.container-overflow{resize:inherit}.resizable:not(.disabled) .container{resize:inherit;overflow:hidden}.disabled{pointer-events:none}slot[name=container]{border-radius:inherit}slot[name=container]::slotted(*){border-radius:inherit;inset:0;pointer-events:none;position:absolute}@layer styles{.start,.middle,.end{display:flex;box-sizing:border-box;height:100%;position:relative}.start{color:var(--_leading-content-color)}.end{color:var(--_trailing-content-color)}.start,.end{align-items:center;justify-content:center}.with-start .start{margin-inline:var(--_with-leading-content-leading-space) var(--_content-space)}.with-end .end{margin-inline:var(--_content-space) var(--_with-trailing-content-trailing-space)}.middle{align-items:stretch;align-self:baseline;flex:1}.content{color:var(--_content-color);display:flex;flex:1;opacity:0;transition:opacity 83ms cubic-bezier(0.2, 0, 0, 1)}.no-label .content,.focused .content,.populated .content{opacity:1;transition-delay:67ms}:is(.disabled,.disable-transitions) .content{transition:none}.content ::slotted(*){all:unset;color:currentColor;font-family:var(--_content-font);font-size:var(--_content-size);line-height:var(--_content-line-height);font-weight:var(--_content-weight);width:100%;overflow-wrap:revert;white-space:revert}.content ::slotted(:not(textarea)){padding-top:var(--_top-space);padding-bottom:var(--_bottom-space)}.content ::slotted(textarea){margin-top:var(--_top-space);margin-bottom:var(--_bottom-space)}:hover .content{color:var(--_hover-content-color)}:hover .start{color:var(--_hover-leading-content-color)}:hover .end{color:var(--_hover-trailing-content-color)}.focused .content{color:var(--_focus-content-color)}.focused .start{color:var(--_focus-leading-content-color)}.focused .end{color:var(--_focus-trailing-content-color)}.disabled .content{color:var(--_disabled-content-color)}.disabled.no-label .content,.disabled.focused .content,.disabled.populated .content{opacity:var(--_disabled-content-opacity)}.disabled .start{color:var(--_disabled-leading-content-color);opacity:var(--_disabled-leading-content-opacity)}.disabled .end{color:var(--_disabled-trailing-content-color);opacity:var(--_disabled-trailing-content-opacity)}.error .content{color:var(--_error-content-color)}.error .start{color:var(--_error-leading-content-color)}.error .end{color:var(--_error-trailing-content-color)}.error:hover .content{color:var(--_error-hover-content-color)}.error:hover .start{color:var(--_error-hover-leading-content-color)}.error:hover .end{color:var(--_error-hover-trailing-content-color)}.error.focused .content{color:var(--_error-focus-content-color)}.error.focused .start{color:var(--_error-focus-leading-content-color)}.error.focused .end{color:var(--_error-focus-trailing-content-color)}}@layer hcm{@media(forced-colors: active){.disabled :is(.start,.content,.end){color:GrayText;opacity:1}}}@layer styles{.label{box-sizing:border-box;color:var(--_label-text-color);overflow:hidden;max-width:100%;text-overflow:ellipsis;white-space:nowrap;z-index:1;font-family:var(--_label-text-font);font-size:var(--_label-text-size);line-height:var(--_label-text-line-height);font-weight:var(--_label-text-weight);width:min-content}.label-wrapper{inset:0;pointer-events:none;position:absolute}.label.resting{position:absolute;top:var(--_top-space)}.label.floating{font-size:var(--_label-text-populated-size);line-height:var(--_label-text-populated-line-height);transform-origin:top left}.label.hidden{opacity:0}.no-label .label{display:none}.label-wrapper{inset:0;position:absolute;text-align:initial}:hover .label{color:var(--_hover-label-text-color)}.focused .label{color:var(--_focus-label-text-color)}.disabled .label{color:var(--_disabled-label-text-color)}.disabled .label:not(.hidden){opacity:var(--_disabled-label-text-opacity)}.error .label{color:var(--_error-label-text-color)}.error:hover .label{color:var(--_error-hover-label-text-color)}.error.focused .label{color:var(--_error-focus-label-text-color)}}@layer hcm{@media(forced-colors: active){.disabled .label:not(.hidden){color:GrayText;opacity:1}}}@layer styles{.supporting-text{color:var(--_supporting-text-color);display:flex;font-family:var(--_supporting-text-font);font-size:var(--_supporting-text-size);line-height:var(--_supporting-text-line-height);font-weight:var(--_supporting-text-weight);gap:16px;justify-content:space-between;padding-inline-start:var(--_supporting-text-leading-space);padding-inline-end:var(--_supporting-text-trailing-space);padding-top:var(--_supporting-text-top-space)}.supporting-text :nth-child(2){flex-shrink:0}:hover .supporting-text{color:var(--_hover-supporting-text-color)}.focus .supporting-text{color:var(--_focus-supporting-text-color)}.disabled .supporting-text{color:var(--_disabled-supporting-text-color);opacity:var(--_disabled-supporting-text-opacity)}.error .supporting-text{color:var(--_error-supporting-text-color)}.error:hover .supporting-text{color:var(--_error-hover-supporting-text-color)}.error.focus .supporting-text{color:var(--_error-focus-supporting-text-color)}}@layer hcm{@media(forced-colors: active){.disabled .supporting-text{color:GrayText;opacity:1}}}
`;let qr=class extends rs{};qr.styles=[is,os];qr=c([B("md-outlined-field")],qr);const ns=C`:host{--_caret-color: var(--md-outlined-text-field-caret-color, var(--md-sys-color-primary, #6750a4));--_disabled-input-text-color: var(--md-outlined-text-field-disabled-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-input-text-opacity: var(--md-outlined-text-field-disabled-input-text-opacity, 0.38);--_disabled-label-text-color: var(--md-outlined-text-field-disabled-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-label-text-opacity: var(--md-outlined-text-field-disabled-label-text-opacity, 0.38);--_disabled-leading-icon-color: var(--md-outlined-text-field-disabled-leading-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-leading-icon-opacity: var(--md-outlined-text-field-disabled-leading-icon-opacity, 0.38);--_disabled-outline-color: var(--md-outlined-text-field-disabled-outline-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-outline-opacity: var(--md-outlined-text-field-disabled-outline-opacity, 0.12);--_disabled-outline-width: var(--md-outlined-text-field-disabled-outline-width, 1px);--_disabled-supporting-text-color: var(--md-outlined-text-field-disabled-supporting-text-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-supporting-text-opacity: var(--md-outlined-text-field-disabled-supporting-text-opacity, 0.38);--_disabled-trailing-icon-color: var(--md-outlined-text-field-disabled-trailing-icon-color, var(--md-sys-color-on-surface, #1d1b20));--_disabled-trailing-icon-opacity: var(--md-outlined-text-field-disabled-trailing-icon-opacity, 0.38);--_error-focus-caret-color: var(--md-outlined-text-field-error-focus-caret-color, var(--md-sys-color-error, #b3261e));--_error-focus-input-text-color: var(--md-outlined-text-field-error-focus-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_error-focus-label-text-color: var(--md-outlined-text-field-error-focus-label-text-color, var(--md-sys-color-error, #b3261e));--_error-focus-leading-icon-color: var(--md-outlined-text-field-error-focus-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_error-focus-outline-color: var(--md-outlined-text-field-error-focus-outline-color, var(--md-sys-color-error, #b3261e));--_error-focus-supporting-text-color: var(--md-outlined-text-field-error-focus-supporting-text-color, var(--md-sys-color-error, #b3261e));--_error-focus-trailing-icon-color: var(--md-outlined-text-field-error-focus-trailing-icon-color, var(--md-sys-color-error, #b3261e));--_error-hover-input-text-color: var(--md-outlined-text-field-error-hover-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_error-hover-label-text-color: var(--md-outlined-text-field-error-hover-label-text-color, var(--md-sys-color-on-error-container, #410e0b));--_error-hover-leading-icon-color: var(--md-outlined-text-field-error-hover-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_error-hover-outline-color: var(--md-outlined-text-field-error-hover-outline-color, var(--md-sys-color-on-error-container, #410e0b));--_error-hover-supporting-text-color: var(--md-outlined-text-field-error-hover-supporting-text-color, var(--md-sys-color-error, #b3261e));--_error-hover-trailing-icon-color: var(--md-outlined-text-field-error-hover-trailing-icon-color, var(--md-sys-color-on-error-container, #410e0b));--_error-input-text-color: var(--md-outlined-text-field-error-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_error-label-text-color: var(--md-outlined-text-field-error-label-text-color, var(--md-sys-color-error, #b3261e));--_error-leading-icon-color: var(--md-outlined-text-field-error-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_error-outline-color: var(--md-outlined-text-field-error-outline-color, var(--md-sys-color-error, #b3261e));--_error-supporting-text-color: var(--md-outlined-text-field-error-supporting-text-color, var(--md-sys-color-error, #b3261e));--_error-trailing-icon-color: var(--md-outlined-text-field-error-trailing-icon-color, var(--md-sys-color-error, #b3261e));--_focus-input-text-color: var(--md-outlined-text-field-focus-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_focus-label-text-color: var(--md-outlined-text-field-focus-label-text-color, var(--md-sys-color-primary, #6750a4));--_focus-leading-icon-color: var(--md-outlined-text-field-focus-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_focus-outline-color: var(--md-outlined-text-field-focus-outline-color, var(--md-sys-color-primary, #6750a4));--_focus-outline-width: var(--md-outlined-text-field-focus-outline-width, 3px);--_focus-supporting-text-color: var(--md-outlined-text-field-focus-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_focus-trailing-icon-color: var(--md-outlined-text-field-focus-trailing-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-input-text-color: var(--md-outlined-text-field-hover-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_hover-label-text-color: var(--md-outlined-text-field-hover-label-text-color, var(--md-sys-color-on-surface, #1d1b20));--_hover-leading-icon-color: var(--md-outlined-text-field-hover-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-outline-color: var(--md-outlined-text-field-hover-outline-color, var(--md-sys-color-on-surface, #1d1b20));--_hover-outline-width: var(--md-outlined-text-field-hover-outline-width, 1px);--_hover-supporting-text-color: var(--md-outlined-text-field-hover-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_hover-trailing-icon-color: var(--md-outlined-text-field-hover-trailing-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_input-text-color: var(--md-outlined-text-field-input-text-color, var(--md-sys-color-on-surface, #1d1b20));--_input-text-font: var(--md-outlined-text-field-input-text-font, var(--md-sys-typescale-body-large-font, var(--md-ref-typeface-plain, Roboto)));--_input-text-line-height: var(--md-outlined-text-field-input-text-line-height, var(--md-sys-typescale-body-large-line-height, 1.5rem));--_input-text-placeholder-color: var(--md-outlined-text-field-input-text-placeholder-color, var(--md-sys-color-on-surface-variant, #49454f));--_input-text-prefix-color: var(--md-outlined-text-field-input-text-prefix-color, var(--md-sys-color-on-surface-variant, #49454f));--_input-text-size: var(--md-outlined-text-field-input-text-size, var(--md-sys-typescale-body-large-size, 1rem));--_input-text-suffix-color: var(--md-outlined-text-field-input-text-suffix-color, var(--md-sys-color-on-surface-variant, #49454f));--_input-text-weight: var(--md-outlined-text-field-input-text-weight, var(--md-sys-typescale-body-large-weight, var(--md-ref-typeface-weight-regular, 400)));--_label-text-color: var(--md-outlined-text-field-label-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_label-text-font: var(--md-outlined-text-field-label-text-font, var(--md-sys-typescale-body-large-font, var(--md-ref-typeface-plain, Roboto)));--_label-text-line-height: var(--md-outlined-text-field-label-text-line-height, var(--md-sys-typescale-body-large-line-height, 1.5rem));--_label-text-populated-line-height: var(--md-outlined-text-field-label-text-populated-line-height, var(--md-sys-typescale-body-small-line-height, 1rem));--_label-text-populated-size: var(--md-outlined-text-field-label-text-populated-size, var(--md-sys-typescale-body-small-size, 0.75rem));--_label-text-size: var(--md-outlined-text-field-label-text-size, var(--md-sys-typescale-body-large-size, 1rem));--_label-text-weight: var(--md-outlined-text-field-label-text-weight, var(--md-sys-typescale-body-large-weight, var(--md-ref-typeface-weight-regular, 400)));--_leading-icon-color: var(--md-outlined-text-field-leading-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_leading-icon-size: var(--md-outlined-text-field-leading-icon-size, 24px);--_outline-color: var(--md-outlined-text-field-outline-color, var(--md-sys-color-outline, #79747e));--_outline-width: var(--md-outlined-text-field-outline-width, 1px);--_supporting-text-color: var(--md-outlined-text-field-supporting-text-color, var(--md-sys-color-on-surface-variant, #49454f));--_supporting-text-font: var(--md-outlined-text-field-supporting-text-font, var(--md-sys-typescale-body-small-font, var(--md-ref-typeface-plain, Roboto)));--_supporting-text-line-height: var(--md-outlined-text-field-supporting-text-line-height, var(--md-sys-typescale-body-small-line-height, 1rem));--_supporting-text-size: var(--md-outlined-text-field-supporting-text-size, var(--md-sys-typescale-body-small-size, 0.75rem));--_supporting-text-weight: var(--md-outlined-text-field-supporting-text-weight, var(--md-sys-typescale-body-small-weight, var(--md-ref-typeface-weight-regular, 400)));--_trailing-icon-color: var(--md-outlined-text-field-trailing-icon-color, var(--md-sys-color-on-surface-variant, #49454f));--_trailing-icon-size: var(--md-outlined-text-field-trailing-icon-size, 24px);--_container-shape-start-start: var(--md-outlined-text-field-container-shape-start-start, var(--md-outlined-text-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_container-shape-start-end: var(--md-outlined-text-field-container-shape-start-end, var(--md-outlined-text-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_container-shape-end-end: var(--md-outlined-text-field-container-shape-end-end, var(--md-outlined-text-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_container-shape-end-start: var(--md-outlined-text-field-container-shape-end-start, var(--md-outlined-text-field-container-shape, var(--md-sys-shape-corner-extra-small, 4px)));--_icon-input-space: var(--md-outlined-text-field-icon-input-space, 16px);--_leading-space: var(--md-outlined-text-field-leading-space, 16px);--_trailing-space: var(--md-outlined-text-field-trailing-space, 16px);--_top-space: var(--md-outlined-text-field-top-space, 16px);--_bottom-space: var(--md-outlined-text-field-bottom-space, 16px);--_input-text-prefix-trailing-space: var(--md-outlined-text-field-input-text-prefix-trailing-space, 2px);--_input-text-suffix-leading-space: var(--md-outlined-text-field-input-text-suffix-leading-space, 2px);--_focus-caret-color: var(--md-outlined-text-field-focus-caret-color, var(--md-sys-color-primary, #6750a4));--_with-leading-icon-leading-space: var(--md-outlined-text-field-with-leading-icon-leading-space, 12px);--_with-trailing-icon-trailing-space: var(--md-outlined-text-field-with-trailing-icon-trailing-space, 12px);--md-outlined-field-bottom-space: var(--_bottom-space);--md-outlined-field-container-shape-end-end: var(--_container-shape-end-end);--md-outlined-field-container-shape-end-start: var(--_container-shape-end-start);--md-outlined-field-container-shape-start-end: var(--_container-shape-start-end);--md-outlined-field-container-shape-start-start: var(--_container-shape-start-start);--md-outlined-field-content-color: var(--_input-text-color);--md-outlined-field-content-font: var(--_input-text-font);--md-outlined-field-content-line-height: var(--_input-text-line-height);--md-outlined-field-content-size: var(--_input-text-size);--md-outlined-field-content-space: var(--_icon-input-space);--md-outlined-field-content-weight: var(--_input-text-weight);--md-outlined-field-disabled-content-color: var(--_disabled-input-text-color);--md-outlined-field-disabled-content-opacity: var(--_disabled-input-text-opacity);--md-outlined-field-disabled-label-text-color: var(--_disabled-label-text-color);--md-outlined-field-disabled-label-text-opacity: var(--_disabled-label-text-opacity);--md-outlined-field-disabled-leading-content-color: var(--_disabled-leading-icon-color);--md-outlined-field-disabled-leading-content-opacity: var(--_disabled-leading-icon-opacity);--md-outlined-field-disabled-outline-color: var(--_disabled-outline-color);--md-outlined-field-disabled-outline-opacity: var(--_disabled-outline-opacity);--md-outlined-field-disabled-outline-width: var(--_disabled-outline-width);--md-outlined-field-disabled-supporting-text-color: var(--_disabled-supporting-text-color);--md-outlined-field-disabled-supporting-text-opacity: var(--_disabled-supporting-text-opacity);--md-outlined-field-disabled-trailing-content-color: var(--_disabled-trailing-icon-color);--md-outlined-field-disabled-trailing-content-opacity: var(--_disabled-trailing-icon-opacity);--md-outlined-field-error-content-color: var(--_error-input-text-color);--md-outlined-field-error-focus-content-color: var(--_error-focus-input-text-color);--md-outlined-field-error-focus-label-text-color: var(--_error-focus-label-text-color);--md-outlined-field-error-focus-leading-content-color: var(--_error-focus-leading-icon-color);--md-outlined-field-error-focus-outline-color: var(--_error-focus-outline-color);--md-outlined-field-error-focus-supporting-text-color: var(--_error-focus-supporting-text-color);--md-outlined-field-error-focus-trailing-content-color: var(--_error-focus-trailing-icon-color);--md-outlined-field-error-hover-content-color: var(--_error-hover-input-text-color);--md-outlined-field-error-hover-label-text-color: var(--_error-hover-label-text-color);--md-outlined-field-error-hover-leading-content-color: var(--_error-hover-leading-icon-color);--md-outlined-field-error-hover-outline-color: var(--_error-hover-outline-color);--md-outlined-field-error-hover-supporting-text-color: var(--_error-hover-supporting-text-color);--md-outlined-field-error-hover-trailing-content-color: var(--_error-hover-trailing-icon-color);--md-outlined-field-error-label-text-color: var(--_error-label-text-color);--md-outlined-field-error-leading-content-color: var(--_error-leading-icon-color);--md-outlined-field-error-outline-color: var(--_error-outline-color);--md-outlined-field-error-supporting-text-color: var(--_error-supporting-text-color);--md-outlined-field-error-trailing-content-color: var(--_error-trailing-icon-color);--md-outlined-field-focus-content-color: var(--_focus-input-text-color);--md-outlined-field-focus-label-text-color: var(--_focus-label-text-color);--md-outlined-field-focus-leading-content-color: var(--_focus-leading-icon-color);--md-outlined-field-focus-outline-color: var(--_focus-outline-color);--md-outlined-field-focus-outline-width: var(--_focus-outline-width);--md-outlined-field-focus-supporting-text-color: var(--_focus-supporting-text-color);--md-outlined-field-focus-trailing-content-color: var(--_focus-trailing-icon-color);--md-outlined-field-hover-content-color: var(--_hover-input-text-color);--md-outlined-field-hover-label-text-color: var(--_hover-label-text-color);--md-outlined-field-hover-leading-content-color: var(--_hover-leading-icon-color);--md-outlined-field-hover-outline-color: var(--_hover-outline-color);--md-outlined-field-hover-outline-width: var(--_hover-outline-width);--md-outlined-field-hover-supporting-text-color: var(--_hover-supporting-text-color);--md-outlined-field-hover-trailing-content-color: var(--_hover-trailing-icon-color);--md-outlined-field-label-text-color: var(--_label-text-color);--md-outlined-field-label-text-font: var(--_label-text-font);--md-outlined-field-label-text-line-height: var(--_label-text-line-height);--md-outlined-field-label-text-populated-line-height: var(--_label-text-populated-line-height);--md-outlined-field-label-text-populated-size: var(--_label-text-populated-size);--md-outlined-field-label-text-size: var(--_label-text-size);--md-outlined-field-label-text-weight: var(--_label-text-weight);--md-outlined-field-leading-content-color: var(--_leading-icon-color);--md-outlined-field-leading-space: var(--_leading-space);--md-outlined-field-outline-color: var(--_outline-color);--md-outlined-field-outline-width: var(--_outline-width);--md-outlined-field-supporting-text-color: var(--_supporting-text-color);--md-outlined-field-supporting-text-font: var(--_supporting-text-font);--md-outlined-field-supporting-text-line-height: var(--_supporting-text-line-height);--md-outlined-field-supporting-text-size: var(--_supporting-text-size);--md-outlined-field-supporting-text-weight: var(--_supporting-text-weight);--md-outlined-field-top-space: var(--_top-space);--md-outlined-field-trailing-content-color: var(--_trailing-icon-color);--md-outlined-field-trailing-space: var(--_trailing-space);--md-outlined-field-with-leading-content-leading-space: var(--_with-leading-icon-leading-space);--md-outlined-field-with-trailing-content-trailing-space: var(--_with-trailing-icon-trailing-space)}
`;const as=o=>o.strings===void 0,ss={},ls=(o,e=ss)=>o._$AH=e;const Xo=io(class extends no{constructor(o){if(super(o),o.type!==ge.PROPERTY&&o.type!==ge.ATTRIBUTE&&o.type!==ge.BOOLEAN_ATTRIBUTE)throw Error("The `live` directive is not allowed on child or event bindings");if(!as(o))throw Error("`live` bindings can only contain a single expression")}render(o){return o}update(o,[e]){if(e===Z||e===f)return e;const t=o.element,r=o.name;if(o.type===ge.PROPERTY){if(e===t[r])return Z}else if(o.type===ge.BOOLEAN_ATTRIBUTE){if(!!e===t.hasAttribute(r))return Z}else if(o.type===ge.ATTRIBUTE&&t.getAttribute(r)===e+"")return Z;return ls(o),e}});const cs={fromAttribute(o){return o??""},toAttribute(o){return o||null}};const Hr=Symbol("onReportValidity"),xt=Symbol("privateCleanupFormListeners"),_t=Symbol("privateDoNotReportInvalid"),wt=Symbol("privateIsSelfReportingValidity"),kt=Symbol("privateCallOnReportValidity");function ds(o){var e,t,r;class i extends o{constructor(...a){super(...a),this[e]=new AbortController,this[t]=!1,this[r]=!1,this.addEventListener("invalid",s=>{this[_t]||!s.isTrusted||this.addEventListener("invalid",()=>{this[kt](s)},{once:!0})},{capture:!0})}checkValidity(){this[_t]=!0;const a=super.checkValidity();return this[_t]=!1,a}reportValidity(){this[wt]=!0;const a=super.reportValidity();return a&&this[kt](null),this[wt]=!1,a}[(e=xt,t=_t,r=wt,kt)](a){const s=a?.defaultPrevented;s||(this[Hr](a),!(!s&&a?.defaultPrevented))||(this[wt]||ps(this[H].form,this))&&this.focus()}[Hr](a){throw new Error("Implement [onReportValidity]")}formAssociatedCallback(a){super.formAssociatedCallback&&super.formAssociatedCallback(a),this[xt].abort(),a&&(this[xt]=new AbortController,us(this,a,()=>{this[kt](null)},this[xt].signal))}}return i}function us(o,e,t,r){const i=hs(e);let n=!1,a,s=!1;i.addEventListener("before",()=>{s=!0,a=new AbortController,n=!1,o.addEventListener("invalid",()=>{n=!0},{signal:a.signal})},{signal:r}),i.addEventListener("after",()=>{s=!1,a?.abort(),!n&&t()},{signal:r}),e.addEventListener("submit",()=>{s||t()},{signal:r})}const lr=new WeakMap;function hs(o){if(!lr.has(o)){const e=new EventTarget;lr.set(o,e);for(const t of["reportValidity","requestSubmit"]){const r=o[t];o[t]=function(){e.dispatchEvent(new Event("before"));const i=Reflect.apply(r,this,arguments);return e.dispatchEvent(new Event("after")),i}}}return lr.get(o)}function ps(o,e){if(!o)return!0;let t;for(const r of o.elements)if(r.matches(":invalid")){t=r;break}return t===e}class ms extends ho{computeValidity({state:e,renderedControl:t}){let r=t;Fe(e)&&!r?(r=this.inputControl||document.createElement("input"),this.inputControl=r):r||(r=this.textAreaControl||document.createElement("textarea"),this.textAreaControl=r);const i=Fe(e)?r:null;if(i&&(i.type=e.type),r.value!==e.value&&(r.value=e.value),r.required=e.required,i){const n=e;n.pattern?i.pattern=n.pattern:i.removeAttribute("pattern"),n.min?i.min=n.min:i.removeAttribute("min"),n.max?i.max=n.max:i.removeAttribute("max"),n.step?i.step=n.step:i.removeAttribute("step")}return(e.minLength??-1)>-1?r.setAttribute("minlength",String(e.minLength)):r.removeAttribute("minlength"),(e.maxLength??-1)>-1?r.setAttribute("maxlength",String(e.maxLength)):r.removeAttribute("maxlength"),{validity:r.validity,validationMessage:r.validationMessage}}equals({state:e},{state:t}){const r=e.type===t.type&&e.value===t.value&&e.required===t.required&&e.minLength===t.minLength&&e.maxLength===t.maxLength;return!Fe(e)||!Fe(t)?r:r&&e.pattern===t.pattern&&e.min===t.min&&e.max===t.max&&e.step===t.step}copy({state:e}){return{state:Fe(e)?this.copyInput(e):this.copyTextArea(e),renderedControl:null}}copyInput(e){const{type:t,pattern:r,min:i,max:n,step:a}=e;return{...this.copySharedState(e),type:t,pattern:r,min:i,max:n,step:a}}copyTextArea(e){return{...this.copySharedState(e),type:e.type}}copySharedState({value:e,required:t,minLength:r,maxLength:i}){return{value:e,required:t,minLength:r,maxLength:i}}}function Fe(o){return o.type!=="textarea"}const fs=Ce(ds(co(uo(st(S)))));class w extends fs{constructor(){super(...arguments),this.error=!1,this.errorText="",this.label="",this.noAsterisk=!1,this.required=!1,this.value="",this.prefixText="",this.suffixText="",this.hasLeadingIcon=!1,this.hasTrailingIcon=!1,this.supportingText="",this.textDirection="",this.rows=2,this.cols=20,this.inputMode="",this.max="",this.maxLength=-1,this.min="",this.minLength=-1,this.noSpinner=!1,this.pattern="",this.placeholder="",this.readOnly=!1,this.multiple=!1,this.step="",this.type="text",this.autocomplete="",this.dirty=!1,this.focused=!1,this.nativeError=!1,this.nativeErrorText=""}get selectionDirection(){return this.getInputOrTextarea().selectionDirection}set selectionDirection(e){this.getInputOrTextarea().selectionDirection=e}get selectionEnd(){return this.getInputOrTextarea().selectionEnd}set selectionEnd(e){this.getInputOrTextarea().selectionEnd=e}get selectionStart(){return this.getInputOrTextarea().selectionStart}set selectionStart(e){this.getInputOrTextarea().selectionStart=e}get valueAsNumber(){const e=this.getInput();return e?e.valueAsNumber:NaN}set valueAsNumber(e){const t=this.getInput();t&&(t.valueAsNumber=e,this.value=t.value)}get valueAsDate(){const e=this.getInput();return e?e.valueAsDate:null}set valueAsDate(e){const t=this.getInput();t&&(t.valueAsDate=e,this.value=t.value)}get hasError(){return this.error||this.nativeError}select(){this.getInputOrTextarea().select()}setRangeText(...e){this.getInputOrTextarea().setRangeText(...e),this.value=this.getInputOrTextarea().value}setSelectionRange(e,t,r){this.getInputOrTextarea().setSelectionRange(e,t,r)}showPicker(){const e=this.getInput();e&&e.showPicker()}stepDown(e){const t=this.getInput();t&&(t.stepDown(e),this.value=t.value)}stepUp(e){const t=this.getInput();t&&(t.stepUp(e),this.value=t.value)}reset(){this.dirty=!1,this.value=this.getAttribute("value")??"",this.nativeError=!1,this.nativeErrorText=""}attributeChangedCallback(e,t,r){e==="value"&&this.dirty||super.attributeChangedCallback(e,t,r)}render(){const e={disabled:this.disabled,error:!this.disabled&&this.hasError,textarea:this.type==="textarea","no-spinner":this.noSpinner};return x`
      <span class="text-field ${J(e)}">
        ${this.renderField()}
      </span>
    `}updated(e){const t=this.getInputOrTextarea().value;this.value!==t&&(this.value=t)}renderField(){return po`<${this.fieldTag}
      class="field"
      count=${this.value.length}
      ?disabled=${this.disabled}
      ?error=${this.hasError}
      error-text=${this.getErrorText()}
      ?focused=${this.focused}
      ?has-end=${this.hasTrailingIcon}
      ?has-start=${this.hasLeadingIcon}
      label=${this.label}
      ?no-asterisk=${this.noAsterisk}
      max=${this.maxLength}
      ?populated=${!!this.value}
      ?required=${this.required}
      ?resizable=${this.type==="textarea"}
      supporting-text=${this.supportingText}
    >
      ${this.renderLeadingIcon()}
      ${this.renderInputOrTextarea()}
      ${this.renderTrailingIcon()}
      <div id="description" slot="aria-describedby"></div>
      <slot name="container" slot="container"></slot>
    </${this.fieldTag}>`}renderLeadingIcon(){return x`
      <span class="icon leading" slot="start">
        <slot name="leading-icon" @slotchange=${this.handleIconChange}></slot>
      </span>
    `}renderTrailingIcon(){return x`
      <span class="icon trailing" slot="end">
        <slot name="trailing-icon" @slotchange=${this.handleIconChange}></slot>
      </span>
    `}renderInputOrTextarea(){const e={direction:this.textDirection},t=this.ariaLabel||this.label||f,r=this.autocomplete,i=(this.maxLength??-1)>-1,n=(this.minLength??-1)>-1;if(this.type==="textarea")return x`
        <textarea
          class="input"
          style=${Or(e)}
          aria-describedby="description"
          aria-invalid=${this.hasError}
          aria-label=${t}
          autocomplete=${r||f}
          name=${this.name||f}
          ?disabled=${this.disabled}
          maxlength=${i?this.maxLength:f}
          minlength=${n?this.minLength:f}
          placeholder=${this.placeholder||f}
          ?readonly=${this.readOnly}
          ?required=${this.required}
          rows=${this.rows}
          cols=${this.cols}
          .value=${Xo(this.value)}
          @change=${this.redispatchEvent}
          @focus=${this.handleFocusChange}
          @blur=${this.handleFocusChange}
          @input=${this.handleInput}
          @select=${this.redispatchEvent}></textarea>
      `;const a=this.renderPrefix(),s=this.renderSuffix(),l=this.inputMode;return x`
      <div class="input-wrapper">
        ${a}
        <input
          class="input"
          style=${Or(e)}
          aria-describedby="description"
          aria-invalid=${this.hasError}
          aria-label=${t}
          autocomplete=${r||f}
          name=${this.name||f}
          ?disabled=${this.disabled}
          inputmode=${l||f}
          max=${this.max||f}
          maxlength=${i?this.maxLength:f}
          min=${this.min||f}
          minlength=${n?this.minLength:f}
          pattern=${this.pattern||f}
          placeholder=${this.placeholder||f}
          ?readonly=${this.readOnly}
          ?required=${this.required}
          ?multiple=${this.multiple}
          step=${this.step||f}
          type=${this.type}
          .value=${Xo(this.value)}
          @change=${this.redispatchEvent}
          @focus=${this.handleFocusChange}
          @blur=${this.handleFocusChange}
          @input=${this.handleInput}
          @select=${this.redispatchEvent} />
        ${s}
      </div>
    `}renderPrefix(){return this.renderAffix(this.prefixText,!1)}renderSuffix(){return this.renderAffix(this.suffixText,!0)}renderAffix(e,t){return e?x`<span class="${J({suffix:t,prefix:!t})}">${e}</span>`:f}getErrorText(){return this.error?this.errorText:this.nativeErrorText}handleFocusChange(){this.focused=this.inputOrTextarea?.matches(":focus")??!1}handleInput(e){this.dirty=!0,this.value=e.target.value}redispatchEvent(e){lo(this,e)}getInputOrTextarea(){return this.inputOrTextarea||(this.connectedCallback(),this.scheduleUpdate()),this.isUpdatePending&&this.scheduleUpdate(),this.inputOrTextarea}getInput(){return this.type==="textarea"?null:this.getInputOrTextarea()}handleIconChange(){this.hasLeadingIcon=this.leadingIcons.length>0,this.hasTrailingIcon=this.trailingIcons.length>0}[ze](){return this.value}formResetCallback(){this.reset()}formStateRestoreCallback(e){this.value=e}focus(){this.getInputOrTextarea().focus()}[rt](){return new ms(()=>({state:this,renderedControl:this.inputOrTextarea}))}[ot](){return this.inputOrTextarea}[Hr](e){e?.preventDefault();const t=this.getErrorText();this.nativeError=!!e,this.nativeErrorText=this.validationMessage,t===this.getErrorText()&&this.field?.reannounceError()}}w.shadowRootOptions={...S.shadowRootOptions,delegatesFocus:!0};c([h({type:Boolean,reflect:!0})],w.prototype,"error",void 0);c([h({attribute:"error-text"})],w.prototype,"errorText",void 0);c([h()],w.prototype,"label",void 0);c([h({type:Boolean,attribute:"no-asterisk"})],w.prototype,"noAsterisk",void 0);c([h({type:Boolean,reflect:!0})],w.prototype,"required",void 0);c([h()],w.prototype,"value",void 0);c([h({attribute:"prefix-text"})],w.prototype,"prefixText",void 0);c([h({attribute:"suffix-text"})],w.prototype,"suffixText",void 0);c([h({type:Boolean,attribute:"has-leading-icon"})],w.prototype,"hasLeadingIcon",void 0);c([h({type:Boolean,attribute:"has-trailing-icon"})],w.prototype,"hasTrailingIcon",void 0);c([h({attribute:"supporting-text"})],w.prototype,"supportingText",void 0);c([h({attribute:"text-direction"})],w.prototype,"textDirection",void 0);c([h({type:Number})],w.prototype,"rows",void 0);c([h({type:Number})],w.prototype,"cols",void 0);c([h({reflect:!0})],w.prototype,"inputMode",void 0);c([h()],w.prototype,"max",void 0);c([h({type:Number})],w.prototype,"maxLength",void 0);c([h()],w.prototype,"min",void 0);c([h({type:Number})],w.prototype,"minLength",void 0);c([h({type:Boolean,attribute:"no-spinner"})],w.prototype,"noSpinner",void 0);c([h()],w.prototype,"pattern",void 0);c([h({reflect:!0,converter:cs})],w.prototype,"placeholder",void 0);c([h({type:Boolean,reflect:!0})],w.prototype,"readOnly",void 0);c([h({type:Boolean,reflect:!0})],w.prototype,"multiple",void 0);c([h()],w.prototype,"step",void 0);c([h({reflect:!0})],w.prototype,"type",void 0);c([h({reflect:!0})],w.prototype,"autocomplete",void 0);c([F()],w.prototype,"dirty",void 0);c([F()],w.prototype,"focused",void 0);c([F()],w.prototype,"nativeError",void 0);c([F()],w.prototype,"nativeErrorText",void 0);c([L(".input")],w.prototype,"inputOrTextarea",void 0);c([L(".field")],w.prototype,"field",void 0);c([fe({slot:"leading-icon"})],w.prototype,"leadingIcons",void 0);c([fe({slot:"trailing-icon"})],w.prototype,"trailingIcons",void 0);class vs extends w{constructor(){super(...arguments),this.fieldTag=ke`md-outlined-field`}}const gs=C`:host{display:inline-flex;outline:none;resize:both;text-align:start;-webkit-tap-highlight-color:rgba(0,0,0,0)}.text-field,.field{width:100%}.text-field{display:inline-flex}.field{cursor:text}.disabled .field{cursor:default}.text-field,.textarea .field{resize:inherit}slot[name=container]{border-radius:inherit}.icon{color:currentColor;display:flex;align-items:center;justify-content:center;fill:currentColor;position:relative}.icon ::slotted(*){display:flex;position:absolute}[has-start] .icon.leading{font-size:var(--_leading-icon-size);height:var(--_leading-icon-size);width:var(--_leading-icon-size)}[has-end] .icon.trailing{font-size:var(--_trailing-icon-size);height:var(--_trailing-icon-size);width:var(--_trailing-icon-size)}.input-wrapper{display:flex}.input-wrapper>*{all:inherit;padding:0}.input{caret-color:var(--_caret-color);overflow-x:hidden;text-align:inherit}.input::placeholder{color:currentColor;opacity:1}.input::-webkit-calendar-picker-indicator{display:none}.input::-webkit-search-decoration,.input::-webkit-search-cancel-button{display:none}@media(forced-colors: active){.input{background:none}}.no-spinner .input::-webkit-inner-spin-button,.no-spinner .input::-webkit-outer-spin-button{display:none}.no-spinner .input[type=number]{-moz-appearance:textfield}:focus-within .input{caret-color:var(--_focus-caret-color)}.error:focus-within .input{caret-color:var(--_error-focus-caret-color)}.text-field:not(.disabled) .prefix{color:var(--_input-text-prefix-color)}.text-field:not(.disabled) .suffix{color:var(--_input-text-suffix-color)}.text-field:not(.disabled) .input::placeholder{color:var(--_input-text-placeholder-color)}.prefix,.suffix{text-wrap:nowrap;width:min-content}.prefix{padding-inline-end:var(--_input-text-prefix-trailing-space)}.suffix{padding-inline-start:var(--_input-text-suffix-leading-space)}
`;let Ur=class extends vs{constructor(){super(...arguments),this.fieldTag=ke`md-outlined-field`}};Ur.styles=[gs,ns];Ur=c([B("md-outlined-text-field")],Ur);let bs=0;function zi(o){return`${o}_callback_${Date.now()}_${bs++}`}function _(o,e={}){return new Promise((t,r)=>{const i=zi("exec");window[i]=(a,s,l)=>{t({errno:a,stdout:s,stderr:l}),n(i)};function n(a){delete window[a]}try{typeof ksu<"u"?ksu.exec(o,JSON.stringify(e),i):t({errno:1,stdout:"",stderr:"ksu is not defined"})}catch(a){r(a),n(i)}})}class cr{constructor(){this.listeners={}}on(e,t){this.listeners[e]||(this.listeners[e]=[]),this.listeners[e].push(t)}emit(e,...t){this.listeners[e]&&this.listeners[e].forEach(r=>r(...t))}}function Y(o,e=[],t={}){const r={listeners:{},stdout:new cr,stderr:new cr,stdin:new cr,on(n,a){this.listeners[n]||(this.listeners[n]=[]),this.listeners[n].push(a)},emit(n,...a){this.listeners[n]&&this.listeners[n].forEach(s=>s(...a))}},i=zi("spawn");window[i]=r,r.on("exit",()=>delete window[i]);try{typeof ksu<"u"?ksu.spawn(o,JSON.stringify(e),JSON.stringify(t),i):setTimeout(()=>{r.stderr.emit("data","ksu is not defined"),r.emit("exit",1)},0)}catch(n){r.emit("error",n),delete window[i]}return r}function Me(o){typeof ksu<"u"?ksu.toast(o):console.log(o)}async function Zo(o){if(typeof globalThis.ksu?.listPackages=="function")try{return JSON.parse(ksu.listPackages(o))}catch{}return new Promise((e,t)=>{const r={all:[],user:["-3"],system:["-s"]};if(!(o in r))return t(new Error(`Unknown listPackages type: ${o}`));let i=[],n="";const a=Y("pm",["list","packages",...r[o]]);a.stdout.on("data",s=>{s.trim()!==""&&i.push(s.trim().replace(/^package:/,""))}),a.stderr.on("data",s=>n+=s),a.on("exit",s=>{if(s!==0)return t(new Error(`pm process exited with code ${s}: ${n.trim()}`));e(i)}),a.on("error",s=>{t(s)})})}function ys(o){return new Promise((e,t)=>{if(!o)return e([]);if(typeof globalThis.ksu?.getPackagesInfo!="function")return t(new Error("ksu.getPackagesInfo is not available."));const r=Array.isArray(o)?o:[o];if(r.length===0)return e([]);try{const i=ksu.getPackagesInfo(JSON.stringify(r)),n=JSON.parse(i);!Array.isArray(o)&&n.length===1?e(n[0]):e(n)}catch(i){t(new Error(`Failed to get package info: ${i.message}`))}})}class Qo extends Event{_wxOrigin;_wxData;get wxOrigin(){return this._wxOrigin}set wxOrigin(e){this._wxOrigin=e}get wx(){return this._wxData}set wx(e){this._wxData=e}constructor(e){super(e,{bubbles:!0,cancelable:!0,composed:!0})}}var xs={cordova:!1};class vo{_initialized=!1;_handlers=new WeakMap;_eventTypes;get eventTypes(){return this._eventTypes}constructor(e=xs){this._initialized||(this._initialized=!0,this._eventTypes={WX_ON_BACK:e.cordova?"backbutton":"back",WX_ON_RESUME:"resume",WX_ON_REFRESH:"refresh",WX_ON_PAUSE:"pause",WX_ON_KEYBOARD:"keyboard",WX_ON_INSETS:"insets"},window.addEventListener("message",t=>{try{if(typeof t.data!="string")return;let r=JSON.parse(t.data);if(!r?.type)return;let i=this._eventTypes[r.type]??r.type;this._dispatch(window,i,r)}catch(r){console.error("[WXEvent] Message error:",r)}}))}_dispatch(e,t,r){let i=new Qo(t);i.wx=r.data,i.wxOrigin="system",e.dispatchEvent(i)}on(e,t,r){this._initialized||new vo;let i=a=>{if(!(a instanceof Qo)){console.warn("[WXEvent] Event is not a WXEvent:",a);return}a.wxOrigin==="system"&&(typeof r=="function"?r(a):r&&typeof r.handleEvent=="function"&&r.handleEvent(a))};this._handlers.has(e)||this._handlers.set(e,new Map);let n=this._handlers.get(e);return n.has(t)||n.set(t,new Set),n.get(t).add({handler:r,wrapper:i}),e.addEventListener(t,i),()=>this.off(e,t,r)}off(e,t,r){let i=this._handlers.get(e);if(i?.has(t)){for(let n of i.get(t))if(n.handler===r){e.removeEventListener(t,n.wrapper),i.get(t).delete(n);break}}}}var Bi={chunkSize:1048576,headers:{"Content-Type":"application/octet-stream"}};async function _s(o,e={}){let t={...Bi,...e};return new Promise((r,i)=>{let n;try{if(n=o,!n)throw new Error("Failed to open file input stream")}catch(u){i(u);return}let a=()=>{try{n?.close()}catch(u){console.error("Error during abort cleanup:",u)}i(new DOMException("The operation was aborted.","AbortError"))};if(t.signal){if(t.signal.aborted){a();return}t.signal.addEventListener("abort",a)}let s=new ReadableStream({async pull(u){try{let d=ws(n,t.chunkSize);if(!d){u.close(),l();return}u.enqueue(d)}catch(d){l(),u.error(d),i(new Error(`Error reading file chunk: ${d}`))}},cancel(u){console.warn("Stream canceled:",u),l()}});function l(){try{t.signal&&t.signal.removeEventListener("abort",a),n?.close()}catch(u){console.error(`Error during cleanup: ${u}`)}}r(s)})}function ws(o,e){try{let t=e?o.readChunk(e):o.read();if(typeof t=="number")return new Uint8Array([t]);if(typeof t=="string"){let r=JSON.parse(t);return r&&Array.isArray(r)&&r.length>0?new Uint8Array(r):null}return null}catch(t){throw new Error("Error reading chunk data: "+t)}}async function ks(o,e={}){let t={...Bi,...e};try{let r=await _s(o,t);return new Response(r,t)}catch(r){throw new Error(`wrapInputStream failed: ${r}`)}}const Es=document.getElementById("app-template").content,se=document.getElementById("apps-list"),it=document.getElementById("update-card");let Qe=[];var Mi=async function(){await _("cat /data/adb/ommega/ommegadata/target.txt").then(({errno:a,stdout:s})=>{a===0?Qe=Jo(s):typeof ksu>"u"?Qe=Jo(`com.example.one
com.example.two!
com.example.three?`):Me("Failed to read target.txt!")});let o={};try{o=(await(await fetch("applist.json")).json()).reduce((l,u)=>(l[u.package_name]=u.app_name,l),{})}catch(a){console.warn("Failed to fetch applist.json:",a),o={}}let e=[],t=[];const r=await _('cat "/data/adb/ommega/ommegadata/system_app" || true'),[i,n]=await Promise.all([Zo("user").catch(()=>[]),Zo("system").catch(()=>[])]);t.push(...i),r.stdout.split(`
`).forEach(a=>{a&&n.includes(a)&&t.push(a)}),t=Array.from(new Set(t)),e=await Promise.all(t.map(async a=>{try{if(typeof globalThis.ksu?.getPackagesInfo!="function")return{appName:(await ys(a)).appLabel,packageName:a};if(typeof $packageManager<"u")return{appName:$packageManager.getApplicationInfo(a,0,0).getLabel(),packageName:a};throw new Error("No pm api found, fallback to old method")}catch{return o[a]&&o[a].trim()!==""?{appName:o[a].trim(),packageName:a}:new Promise(l=>{const u=Y("sh",[`${I}/common/get_extra.sh`,"--appname",a],{env:{PATH:`$PATH:${I}/common/bin:/data/data/com.termux/files/usr/bin`}});u.stdout.on("data",d=>{l({appName:d.trim()===""?a:d.trim(),packageName:a})}),u.on("exit",d=>{d!==0&&l({appName:a,packageName:a})})})}})),$s(e)};var $s=function(o){const e=o.sort((i,n)=>{const a=Qe.includes(i.packageName),s=Qe.includes(n.packageName);return a!==s?a?-1:1:(i.appName||"").localeCompare(n.appName||"")});se.innerHTML="",an.style.display="none",document.querySelector(".floating-btn").classList.remove("hide"),it&&se.appendChild(it);let t=!1;(typeof $packageManager<"u"||typeof globalThis.ksu?.listPackages=="function")&&(t=!0);const r=i=>{if(i>=e.length){document.querySelector(".uninstall-container").style.display="flex",Is(),Ss(),Di(),Ul(),t&&As();return}const{appName:n,packageName:a}=e[i],s=document.importNode(Es,!0);s.querySelector(".content").setAttribute("data-package",a);const u=s.querySelector(".name");u.setAttribute("for",`checkbox-${a}`),u.innerHTML=`
            <div class="app-icon-container" style="display:${t?"flex":"none"};">
                <div class="loader" data-package="${ommegaEsc(a)}"></div>
                <img class="app-icon" data-package="${ommegaEsc(a)}" />
            </div>
            <div class="app-info">
                <div class="app-name">${ommegaEsc(n)}</div>
                <div class="package-name">${ommegaEsc(a)}</div>
            </div>
        `;const d=s.querySelector("md-checkbox");d.id=`checkbox-${a}`,Qe.includes(a)&&(d.checked=!0,s.querySelector(".card").classList.add("selected")),se.appendChild(s),r(i+1)};r(0)};function As(){const o=new IntersectionObserver(t=>{t.forEach(r=>{if(r.isIntersecting){const i=r.target,n=i.querySelector(".app-icon").getAttribute("data-package");n&&(Cs(n),o.unobserve(i))}})},{rootMargin:"100px",threshold:.1});document.querySelectorAll(".app-icon-container").forEach(t=>{o.observe(t)})}const dr=new Map;function Cs(o){const e=document.querySelector(`.app-icon[data-package="${o}"]`),t=document.querySelector(`.loader[data-package="${o}"]`);if(typeof globalThis.ksu?.getPackagesInfo=="function")e.onload=()=>{t.style.display="none",e.style.opacity="1"},e.onerror=()=>{},e.src="ksu://icon/"+o;else if(dr.has(o))e.src=dr.get(o),t.style.display="none",e.style.opacity="1";else if(typeof $packageManager<"u"){const r=$packageManager.getApplicationIcon(o,0,0);ks(r).then(i=>i.arrayBuffer()).then(i=>{const n="data:image/png;base64,"+Ts(i);dr.set(o,n),e.src=n,t.style.display="none",e.style.opacity="1"})}}function Ts(o){const e=new Uint8Array(o);let t="";return e.forEach(r=>t+=String.fromCharCode(r)),btoa(t)}function Jo(o){return pe.length=0,me.length=0,o.split(`
`).map(t=>{const r=t.trim();return r.endsWith("!")?pe.push(r.slice(0,-1)):r.endsWith("?")&&me.push(r.slice(0,-1)),r.replace(/[!?]/g,"")}).filter(t=>t.trim()!=="")}let ur=!1;function Is(){se.querySelectorAll(".card").forEach(e=>{const t=e.querySelector(".checkbox");e.onclick=()=>{ur||(t.checked=!t.checked,e.classList.toggle("selected",t.checked))}}),document.querySelectorAll("md-menu").forEach(e=>{e.dataset.closeListener||(e.addEventListener("closing",()=>ur=!0),e.addEventListener("closed",()=>ur=!1),e.dataset.closeListener="true")})}function Ss(){const o=document.getElementById("mode-dialog"),e=document.getElementById("mode-dialog-appname");let t,r=null;function i(d){r=d;const p=d.getAttribute("data-package"),m=d.querySelector(".app-name"),v=m?m.textContent:p;e.innerHTML=`${ommegaEsc(v)}<br>${ommegaEsc(p)}`;const g=pe.includes(p),b=me.includes(p);document.getElementById("mode-default").checked=!g&&!b,document.getElementById("mode-generate").checked=g,document.getElementById("mode-hack").checked=b,o.show()}function n(d){if(!r||!d){o.close(),r=null;return}const p=r.getAttribute("data-package"),m=pe.indexOf(p);m>-1&&pe.splice(m,1);const v=me.indexOf(p);v>-1&&me.splice(v,1),d==="generate"?pe.push(p):d==="hack"&&me.push(p),Di(),r=null,setTimeout(()=>o.close(),200)}const a=document.getElementById("mode-default"),s=document.getElementById("mode-generate"),l=document.getElementById("mode-hack");a.addEventListener("click",()=>n("normal")),s.addEventListener("click",()=>n("generate")),l.addEventListener("click",()=>n("hack")),document.getElementById("mode-cancel").addEventListener("click",()=>n()),se.querySelectorAll(".card").forEach(d=>{d.addEventListener("pointerdown",p=>{const m=d.querySelector("md-checkbox");m&&m.checked&&(t=setTimeout(()=>i(d),500))}),d.addEventListener("pointerup",()=>clearTimeout(t)),d.addEventListener("pointercancel",()=>clearTimeout(t))})}function Di(){se.querySelectorAll(".card").forEach(e=>{const t=e.getAttribute("data-package"),r=e.querySelector("md-checkbox");r.classList.remove("checkbox-checked-generate","checkbox-checked-hack"),pe.includes(t)?r.classList.add("checkbox-checked-generate"):me.includes(t)?r.classList.add("checkbox-checked-hack"):r.checked&&r.classList.remove("checkbox-checked-generate","checkbox-checked-hack")})}const Et=document.getElementById("language-menu"),Rs=["ar","fa","he","ur","ps","sd","ku","yi","dv"];let Ee={},$t={},At=["en"],Ni={};function ei(o){const r=new DOMParser().parseFromString(o,"text/xml").getElementsByTagName("string"),i={};for(let n=0;n<r.length;n++){const a=r[n],s=a.getAttribute("name"),l=a.textContent;i[s]=l}return i}async function Ls(){const o=navigator.language||navigator.userLanguage,e=o.split("-")[0];try{const r=await(await fetch("locales/languages.json")).json();At=Object.keys(r),Ni=r;const i=localStorage.getItem("trickyAddonLanguage");return i!=="default"&&At.includes(i)?i:At.includes(o)?o:At.includes(e)?e:(localStorage.removeItem("trickyAddonLanguage"),"en")}catch(t){return console.error("Error detecting user language:",t),"en"}}async function Os(){try{const e=await(await fetch("./locales/strings/en.xml")).text();$t=ei(e);const t=await Ls();if(t!=="en"){const n=await(await fetch(`./locales/strings/${t}.xml`)).text(),a=ei(n);Ee={...$t,...a}}else Ee=$t;const r=Rs.includes(t.split("-")[0]);document.documentElement.setAttribute("dir",r?"rtl":"ltr"),await zs()}catch(o){console.error("Error loading translations:",o),Ee=$t}Ps()}function Ps(){document.querySelectorAll("[data-i18n]").forEach(o=>{const e=o.getAttribute("data-i18n"),t=Ee[e];t&&(o.hasAttribute("placeholder")?o.setAttribute("placeholder",t):o.hasAttribute("label")?o.setAttribute("label",t):o.textContent=t)})}function ti(o){localStorage.setItem("trickyAddonLanguage",o),window.location.reload()}async function zs(){Et.innerHTML="";const o=document.createElement("md-menu-item");o.className="top-inset",o.setAttribute("data-i18n","system_default"),o.onclick=()=>ti("default"),Et.appendChild(o),Object.entries(Ni).map(([r,i])=>({lang:r,name:i})).sort((r,i)=>r.name.localeCompare(i.name)).forEach(({lang:r,name:i})=>{const n=document.createElement("md-menu-item");n.textContent=i,n.onclick=()=>ti(r),Et.appendChild(n)});const t=document.createElement("md-menu-item");t.className="bottom-inset",Et.appendChild(t)}let zt;const Q=document.getElementById("file-selector-dialog");let D="/storage/emulated/0/Download";function Fi(){const o=Q.querySelector(".current-path"),e=D.split("/").filter(Boolean),t=e.map((r,i)=>`<span class="path-segment" data-path="${ommegaEsc("/"+e.slice(0,i+1).join("/"))}">${ommegaEsc(r)}</span>`).join('<span class="separator">�?/span>');o.innerHTML=t,o.scrollTo({left:o.scrollWidth,behavior:"smooth"})}async function Yt(o,e=!1){const t=Q.querySelector(".file-list");e||(t.classList.add("switching"),await new Promise(i=>setTimeout(i,150)));const r=await _(`
        cd ${ommegaShellQuote(o)}
        find . -maxdepth 1 -type f -name ${ommegaShellQuote("*."+zt)} -o -type d ! -name ".*" -o -type l | sort
    `);if(r.errno===0){const i=r.stdout.split(`
`).filter(Boolean).map(n=>({path:o+"/"+n.replace(/^\.\//,""),name:n.split("/").pop(),isDirectory:!n.endsWith("."+zt)}));if(t.innerHTML="",D!=="/storage/emulated/0"){const n=document.createElement("div");n.className="file-item",n.innerHTML=`
                <md-ripple></md-ripple>
                <md-icon>folder</md-icon>
                <span>..</span>
            `,n.addEventListener("click",()=>{Q.querySelector(".back-button").click()}),t.appendChild(n)}i.forEach(n=>{if(n.path===o)return;const a=document.createElement("div");a.className="file-item",a.innerHTML=`
                <md-ripple></md-ripple>
                <md-icon>${n.isDirectory?"folder":"description"}</md-icon>
                <span>${ommegaEsc(n.name)}</span>
            `,a.addEventListener("click",async()=>{if(n.isDirectory){D=n.path;const s=document.querySelector(".current-path");s.innerHTML=D.split("/").filter(Boolean).map(ommegaEsc).join('<span class="separator">�?/span>'),s.scrollTo({left:s.scrollWidth,behavior:"smooth"}),await Yt(n.path)}}),t.appendChild(a)}),e||t.classList.remove("switching")}else console.error("Error listing files:",r.stderr),e||t.classList.remove("switching");Fi()}Q.querySelector(".current-path").addEventListener("click",async o=>{const e=o.target.closest(".path-segment");if(!e)return;const t=e.dataset.path;if(!t||t===D)return;const r=e.textContent;(r==="storage"||r==="emulated")&&D==="/storage/emulated/0"||(t.split("/").length<=3?D="/storage/emulated/0":D=t,Fi(),await Yt(D))});Q.querySelector(".back-button").addEventListener("click",async()=>{if(D==="/storage/emulated/0")return;D=D.split("/").slice(0,-1).join("/"),D===""&&(D="/storage/emulated/0");const o=Q.querySelector(".current-path");o.innerHTML=D.split("/").filter(Boolean).map(ommegaEsc).join('<span class="separator">�?/span>'),o.scrollTo({left:o.scrollWidth,behavior:"smooth"}),await Yt(D)});Q.querySelector(".close-selector").addEventListener("click",()=>Q.close());async function Bs(o){zt=o,D="/storage/emulated/0/Download",Q.show();const e=Q.querySelector(".current-path");return e.innerHTML=D.split("/").filter(Boolean).map(ommegaEsc).join('<span class="separator">�?/span>'),e.scrollTo({left:e.scrollWidth,behavior:"smooth"}),await Yt(D,!0),new Promise((t,r)=>{Q.querySelector(".file-list").addEventListener("click",n=>{const a=n.target.closest(".file-item");a&&a.querySelector("span").textContent.endsWith("."+zt)&&_(`cat ${ommegaShellQuote(D+"/"+a.querySelector("span").textContent)}`).then(({errno:s,stdout:l,stderr:u})=>{s===0?t(l):r(u),Q.close()})})})}var qi=function(o){document.querySelectorAll("md-checkbox").forEach(e=>{const t=e.closest(".card");t&&t.style.display!=="none"&&(e.checked=o,t.classList.toggle("selected",o))})};document.querySelector(".menu-item-button-container").addEventListener("click",o=>{document.getElementById("menu-options").close()});document.getElementById("select-all").onclick=()=>qi(!0);document.getElementById("deselect-all").onclick=()=>qi(!1);document.getElementById("select-denylist").onclick=()=>{_(`magisk --denylist ls 2>/dev/null | awk -F'|' '{print $1}' | grep -v "isolated" | sort -u`).then(({errno:o,stdout:e})=>{if(o===0){const t=e.split(`
`).map(r=>r.trim()).filter(Boolean);document.querySelectorAll(".card").forEach(r=>{const i=r.getAttribute("data-package");t.includes(i)&&(r.querySelector("md-checkbox").checked=!0,r.classList.add("selected"))}),_('touch "/data/adb/ommega/ommegadata/target_from_denylist"')}else Me("Failed to read DenyList!")})};document.getElementById("deselect-unnecessary").onclick=async()=>{try{const o=await fetch("https://raw.githubusercontent.com/KOWX712/Tricky-Addon-Update-Target-List/main/more-exclude.json").then(e=>{if(!e.ok)throw new Error(`HTTP error! status: ${e.status}`);return e.json()}).catch(async()=>fetch("https://hub.gitmirror.com/raw.githubusercontent.com/KOWX712/Tricky-Addon-Update-Target-List/main/more-exclude.json").then(e=>{if(!e.ok)throw new Error(`HTTP error! status: ${e.status}`);return e.json()})).then(e=>e.data.flatMap(t=>t.apps).map(t=>t["package-name"]).join(`
`)).catch(e=>{throw Me("Failed to download unnecessary apps!"),e});_(`sh ${I}/common/get_extra.sh --xposed`).then(({stdout:e})=>{const t=o.split(`
`).map(r=>r.trim()).filter(Boolean).concat(e.split(`
`).map(r=>r.trim()).filter(Boolean));document.querySelectorAll(".card").forEach(r=>{const i=r.getAttribute("data-package");t.includes(i)&&(r.querySelector("md-checkbox").checked=!1,r.classList.remove("selected"))})})}catch(o){Me("Failed to get unnecessary apps!"),console.error("Failed to get unnecessary apps:",o)}};async function Ms(){const o=document.getElementById("add-system-app-dialog");document.getElementById("add-system-app").onclick=()=>{e(),o.show()},document.getElementById("add-system-app-button").onclick=async()=>{const t=document.getElementById("system-app-input"),r=t.value.trim();r&&_(`pm list packages -s | grep -q ${r}`).then(({errno:i})=>{i!==0?y("prompt_system_app_not_found",!1):(_(`
                            touch "/data/adb/ommega/ommegadata/system_app"
                            echo "${r}" >> "/data/adb/ommega/ommegadata/system_app"
                            echo "${r}" >> "/data/adb/ommega/ommegadata/target.txt"
                        `),t.value="",o.close(),qt())})},document.getElementById("cancel-add-system-app").onclick=()=>o.close();async function e(){const t=document.querySelector(".current-system-app-list"),r=document.querySelector(".current-system-app-list-content");r.innerHTML="";const{errno:i,stdout:n}=await _(`[ -f "/data/adb/ommega/ommegadata/system_app" ] && cat "/data/adb/ommega/ommegadata/system_app" | sed '/^#/d; /^$/d'`);i!==0||n.trim()===""?t.style.display="none":n.split(`
`).forEach(a=>{a.trim()!==""&&(r.innerHTML+=`
                        <div class="system-app-item">
                            <span>${a}</span>
                            <md-filled-icon-button class="remove-system-app-button">
                                <md-icon>delete</md-icon>
                            </md-filled-icon-button>
                        </div>
                    `)}),document.querySelectorAll(".remove-system-app-button").forEach(a=>{a.onclick=()=>{const s=a.closest(".system-app-item").querySelector("span").textContent;_(`
                    sed -i "/${s}/d" "/data/adb/ommega/ommegadata/system_app"
                    sed -i "/${s}/d" "/data/adb/ommega/ommegadata/target.txt"
                `).then(()=>{o.close(),qt()})}})}}document.querySelectorAll(".sub-menu-entry").forEach(o=>{const e=o.parentElement;o.addEventListener("click",t=>{t.stopPropagation(),e.open?e.close():e.show()}),e.querySelector("md-menu").addEventListener("opening",()=>e.open=!0),e.querySelector("md-menu").addEventListener("closing",()=>e.open=!1)});async function go(o){const{errno:e}=await _(`
        mv -f /data/adb/ommega/ommegadata/keybox.xml /data/adb/ommega/ommegadata/keybox.xml.bak 2>/dev/null
        cat << 'KB_EOF' > /data/adb/ommega/ommegadata/keybox.xml
${o}
KB_EOF
        chmod 644 /data/adb/ommega/ommegadata/keybox.xml
    `);return e===0}async function Ds(){const o=`<?xml version="1.0" encoding="UTF-8"?>
<AndroidAttestation>
    <NumberOfKeyboxes>1</NumberOfKeyboxes>
    <Keybox DeviceID="sw">
        <Key algorithm="ecdsa">
            <PrivateKey format="pem">
                -----BEGIN EC PRIVATE KEY-----
                MHcCAQEEICHghkMqFRmEWc82OlD8FMnarfk19SfC39ceTW28QuVEoAoGCCqGSM49
                AwEHoUQDQgAE6555+EJjWazLKpFMiYbMcK2QZpOCqXMmE/6sy/ghJ0whdJdKKv6l
                uU1/ZtTgZRBmNbxTt6CjpnFYPts+Ea4QFA==
                -----END EC PRIVATE KEY-----
            </PrivateKey>
            <CertificateChain>
                <NumberOfCertificates>2</NumberOfCertificates>
                <Certificate format="pem">
                    -----BEGIN CERTIFICATE-----
                    MIICeDCCAh6gAwIBAgICEAEwCgYIKoZIzj0EAwIwgZgxCzAJBgNVBAYTAlVTMRMw
                    EQYDVQQIDApDYWxpZm9ybmlhMRYwFAYDVQQHDA1Nb3VudGFpbiBWaWV3MRUwEwYD
                    VQQKDAxHb29nbGUsIEluYy4xEDAOBgNVBAsMB0FuZHJvaWQxMzAxBgNVBAMMKkFu
                    ZHJvaWQgS2V5c3RvcmUgU29mdHdhcmUgQXR0ZXN0YXRpb24gUm9vdDAeFw0xNjAx
                    MTEwMDQ2MDlaFw0yNjAxMDgwMDQ2MDlaMIGIMQswCQYDVQQGEwJVUzETMBEGA1UE
                    CAwKQ2FsaWZvcm5pYTEVMBMGA1UECgwMR29vZ2xlLCBJbmMuMRAwDgYDVQQLDAdB
                    bmRyb2lkMTswOQYDVQQDDDJBbmRyb2lkIEtleXN0b3JlIFNvZnR3YXJlIEF0dGVz
                    dGF0aW9uIEludGVybWVkaWF0ZTBZMBMGByqGSM49AgEGCCqGSM49AwEHA0IABOue
                    efhCY1msyyqRTImGzHCtkGaTgqlzJhP+rMv4ISdMIXSXSir+pblNf2bU4GUQZjW8
                    U7ego6ZxWD7bPhGuEBSjZjBkMB0GA1UdDgQWBBQ//KzWGrE6noEguNUlHMVlux6R
                    qTAfBgNVHSMEGDAWgBTIrel3TEXDo88NFhDkeUM6IVowzzASBgNVHRMBAf8ECDAG
                    AQH/AgEAMA4GA1UdDwEB/wQEAwIChDAKBggqhkjOPQQDAgNIADBFAiBLipt77oK8
                    wDOHri/AiZi03cONqycqRZ9pDMfDktQPjgIhAO7aAV229DLp1IQ7YkyUBO86fMy9
                    Xvsiu+f+uXc/WT/7
                    -----END CERTIFICATE-----
                </Certificate>
                <Certificate format="pem">
                    -----BEGIN CERTIFICATE-----
                    MIICizCCAjKgAwIBAgIJAKIFntEOQ1tXMAoGCCqGSM49BAMCMIGYMQswCQYDVQQG
                    EwJVUzETMBEGA1UECAwKQ2FsaWZvcm5pYTEWMBQGA1UEBwwNTW91bnRhaW4gVmll
                    dzEVMBMGA1UECgwMR29vZ2xlLCBJbmMuMRAwDgYDVQQLDAdBbmRyb2lkMTMwMQYD
                    VQQDDCpBbmRyb2lkIEtleXN0b3JlIFNvZnR3YXJlIEF0dGVzdGF0aW9uIFJvb3Qw
                    HhcNMTYwMTExMDA0MzUwWhcNMzYwMTA2MDA0MzUwWjCBmDELMAkGA1UEBhMCVVMx
                    EzARBgNVBAgMCkNhbGlmb3JuaWExFjAUBgNVBAcMDU1vdW50YWluIFZpZXcxFTAT
                    BgNVBAoMDEdvb2dsZSwgSW5jLjEQMA4GA1UECwwHQW5kcm9pZDEzMDEGA1UEAwwq
                    QW5kcm9pZCBLZXlzdG9yZSBTb2Z0d2FyZSBBdHRlc3RhdGlvbiBSb290MFkwEwYH
                    KoZIzj0CAQYIKoZIzj0DAQcDQgAE7l1ex+HA220Dpn7mthvsTWpdamguD/9/SQ59
                    dx9EIm29sa/6FsvHrcV30lacqrewLVQBXT5DKyqO107sSHVBpKNjMGEwHQYDVR0O
                    BBYEFMit6XdMRcOjzw0WEOR5QzohWjDPMB8GA1UdIwQYMBaAFMit6XdMRcOjzw0W
                    EOR5QzohWjDPMA8GA1UdEwEB/wQFMAMBAf8wDgYDVR0PAQH/BAQDAgKEMAoGCCqG
                    SM49BAMCA0cAMEQCIDUho++LNEYenNVg8x1YiSBq3KNlQfYNns6KGYxmSGB7AiBN
                    C/NR2TB8fVvaNTQdqEcbY6WFZTytTySn502vQX3xvw==
                    -----END CERTIFICATE-----
                </Certificate>
            </CertificateChain>
        </Key>
        <Key algorithm="rsa">
            <PrivateKey format="pem">
                -----BEGIN RSA PRIVATE KEY-----
                MIICXQIBAAKBgQDAgyPcVogbuDAgafWwhWHG7r5/BeL1qEIEir6LR752/q7yXPKb
                KvoyABQWAUKZiaFfz8aBXrNjWDwv0vIL5Jgyg92BSxbX4YVBeuVKvClqOm21wAQI
                O2jFVsHwIzmRZBmGTVC3TUCuykhMdzVsiVoMJ1q/rEmdXX0jYvKcXgLocQIDAQAB
                AoGBAL6GCwuZqAKm+xpZQ4p7txUGWwmjbcbpysxr88AsNNfXnpTGYGQo2Ix7f2V3
                wc3qZAdKvo5yht8fCBHclygmCGjeldMu/Ja20IT/JxpfYN78xwPno45uKbqaPF/C
                woB2tqiWrx0014gozpvdsfNPnJQEQweBKY4gExZyW728mTpBAkEA4cbZJ2RsCRbs
                NoJtWUmDdAwh8bB0xKGlmGfGaXlchdPcRkxbkp6Uv7NODcxQFLEPEzQat/3V9gQU
                0qMmytQcxQJBANpIWZd4XNVjD7D9jFJU+Y5TjhiYOq6ea35qWntdNDdVuSGOvUAy
                DSg4fXifdvohi8wti2il9kGPu+ylF5qzr70CQFD+/DJklVlhbtZTThVFCTKdk6PY
                ENvlvbmCKSz3i9i624Agro1X9LcdBThv/p6dsnHKNHejSZnbdvjl7OnA1J0CQBW3
                TPJ8zv+Ls2vwTZ2DRrCaL3DS9EObDyasfgP36dH3fUuRX9KbKCPwOstdUgDghX/y
                qAPpPu6W1iNc6VRCvCECQQCQp0XaiXCyzWSWYDJCKMX4KFb/1mW6moXI1g8bi+5x
                fs0scurgHa2GunZU1M9FrbXx8rMdn4Eiz6XxpVcPmy0l
                -----END RSA PRIVATE KEY-----
            </PrivateKey>
        </Key>
    </Keybox>
</AndroidAttestation>`;const e=await go(o);y(e?"prompt_aosp_key_set":"prompt_key_set_error",e)}document.getElementById("aospkb").onclick=Ds;async function Ns(o,e,t){try{const{errno:n,stdout:r}=await Promise.race([new Promise((a,s)=>setTimeout(()=>s(new Error("timeout")),15000)),_(`curl --connect-timeout 8 -sL '${o}' 2>/dev/null || busybox wget -T 8 --no-check-certificate -qO- '${o}' 2>/dev/null || curl --connect-timeout 8 -sL '${e}' 2>/dev/null || busybox wget -T 8 --no-check-certificate -qO- '${e}' 2>/dev/null`)]);if(n!==0||!r.trim()){y("prompt_no_valid",!1);return}try{let i;if(t){const s=r.trim().replace(/[^0-9a-fA-F]/g,"");if(s.length%2!==0){y("prompt_key_set_error",!1);return}const l=new Uint8Array(Array.from({length:s.length/2},(p,m)=>parseInt(s.substr(m*2,2),16))),d=new TextDecoder().decode(l);i=atob(d)}else{i=atob(r.trim())}if(await go(i))y("prompt_valid_key_set");else throw new Error("Failed to copy valid keybox")}catch{y("prompt_key_set_error",!1)}}catch{y("prompt_no_internet",!1)}}document.getElementById("devicekb").onclick=async()=>{const o=`<?xml version="1.0" encoding="UTF-8"?>
<AndroidAttestation>
    <NumberOfKeyboxes>1</NumberOfKeyboxes>
    <Keybox DeviceID="ANDROID-5815A10A">
        <Key algorithm="ecdsa">
            <PrivateKey format="pem">
-----BEGIN EC PRIVATE KEY-----
MHcCAQEEIIQJEOKkrRLyMajmwO7N8DNlbfjx5cabOCjdYTmhR1Z1oAoGCCqGSM49
AwEHoUQDQgAEzyZRoW3JBDZiEQTPq5Sh3jtWMZrsLh86VjGFy8N3ygZQhQLw1Gcn
rg3Dw6v3SxVzG5WJeCLJr3MjqyGjfw4yBg==
-----END EC PRIVATE KEY-----
            </PrivateKey>
            <CertificateChain>
                <NumberOfCertificates>2</NumberOfCertificates>
                <Certificate format="pem">
-----BEGIN CERTIFICATE-----
MIIBojCCAUigAwIBAgIUJd50Q3FxShl1I8SJHBsGVDweBNAwCgYIKoZIzj0EAwIw
OTELMAkGA1UEBhMCVVMxEDAOBgNVBAoMB0FuZHJvaWQxGDAWBgNVBAMMD0FuZHJv
aWQgUm9vdCBDQTAeFw0yNjA1MTIwODE3MDVaFw00OTAxMDEwMDAwMDBaMEExCzAJ
BgNVBAYTAlVTMRAwDgYDVQQKDAdBbmRyb2lkMSAwHgYDVQQDDBdBbmRyb2lkIElu
dGVybWVkaWF0ZSBDQTBZMBMGByqGSM49AgEGCCqGSM49AwEHA0IABM8mUaFtyQQ2
YhEEz6uUod47VjGa7C4fOlYxhcvDd8oGUIUC8NRnJ64Nw8Or90sVcxuViXgiya9z
I6sho38OMgajJjAkMA4GA1UdDwEB/wQEAwIBhjASBgNVHRMBAf8ECDAGAQH/AgEA
MAoGCCqGSM49BAMCA0gAMEUCIGNSwWGAb7QBanInotkgU3t1HCj7BNdH0iMHX7Il
GO9gAiEAv5aij8IUZH5VjA+K4fSa14vyS4Pn6nFGfW5m4Zsz09E=
-----END CERTIFICATE-----
                </Certificate>
                <Certificate format="pem">
-----BEGIN CERTIFICATE-----
MIIBmTCCAT+gAwIBAgIUFb7CabffckZRGpwna6oBJuUOdL0wCgYIKoZIzj0EAwIw
OTELMAkGA1UEBhMCVVMxEDAOBgNVBAoMB0FuZHJvaWQxGDAWBgNVBAMMD0FuZHJv
aWQgUm9vdCBDQTAgFw0yNjA1MTIwODE3MDVaGA8yMDUwMDEwMTAwMDAwMFowOTEL
MAkGA1UEBhMCVVMxEDAOBgNVBAoMB0FuZHJvaWQxGDAWBgNVBAMMD0FuZHJvaWQg
Um9vdCBDQTBZMBMGByqGSM49AgEGCCqGSM49AwEHA0IABAjzW2mQ0BQxive39dc5
GXR4CDLLpme5g8s0oL+bilKEUGYdZNehAa35f39BbAAt796IRP5QNnMu4drVhZ/w
OsijIzAhMA4GA1UdDwEB/wQEAwIBhjAPBgNVHRMBAf8EBTADAQH/MAoGCCqGSM49
BAMCA0gAMEUCICNgyusHCjy56Rf8B85jlyReQVIlYyb8bNLyVF+lXLcNAiEA6nfw
xl/U8d9QbA6GBEIQ3sabvcKgdjRmVFh0S6wq7jM=
-----END CERTIFICATE-----
                </Certificate>
            </CertificateChain>
        </Key>
    </Keybox>
</AndroidAttestation>`;if(await go(o))y("prompt_unknown_key_set");else y("prompt_key_set_error",!1)};document.getElementById("validkb").onclick=()=>{Ns("https://raw.githubusercontent.com/Yurii0307/yurikey/main/key","https://hub.gitmirror.com/raw.githubusercontent.com/Yurii0307/yurikey/main/key")};document.getElementById("customkb").onclick=async()=>{try{const o=await Bs("xml"),e=await go(o);y(e?"prompt_custom_key_set":"prompt_key_set_error",e)}catch{y("prompt_key_set_error",!1)}};const KBDialog=document.getElementById("keybox-dialog");document.getElementById("close-keybox").onclick=()=>KBDialog.close();document.getElementById("kowkb").onclick=()=>{Ns("https://raw.githubusercontent.com/KOWX712/Tricky-Addon-Update-Target-List/keybox/.extra","https://hub.gitmirror.com/raw.githubusercontent.com/KOWX712/Tricky-Addon-Update-Target-List/keybox/.extra",true)};const Hi=document.getElementById("help-dialog");document.getElementById("help").onclick=()=>Hi.show();document.getElementById("close-help").onclick=()=>Hi.close();const le=document.getElementById("search"),bo=document.getElementById("search-button"),Fs=document.getElementById("clear-btn"),qs=document.getElementById("menu-button"),ri=document.getElementById("menu-options");bo.onclick=()=>{le.classList.add("show"),le.focus()};le.addEventListener("focus",()=>{bo.style.pointerEvents="none",document.querySelectorAll(".search-bg").forEach(o=>{o.classList.add("hide")})});le.addEventListener("blur",()=>{le.value===""&&(le.classList.remove("show"),bo.style.pointerEvents="auto",document.querySelectorAll(".search-bg").forEach(o=>{o.classList.remove("hide")}))});le.addEventListener("input",o=>{const e=o.target.value.toLowerCase();se.querySelectorAll(".card").forEach(r=>{const i=r.querySelector(".name").textContent.toLowerCase();const b=r.closest(".card-box")||r;b.style.display=i.includes(e)?"":"none",r.style.display="flex"}),window.scrollTo(0,0)});Fs.addEventListener("click",()=>{le.value="",le.blur(),window.scrollTo(0,0),se.querySelectorAll(".card-box").forEach(e=>e.style.display=""),se.querySelectorAll(".card").forEach(e=>e.style.display="flex")});qs.addEventListener("click",()=>{ri.open=!ri.open});function yo(){return{async:!1,breaks:!1,extensions:null,gfm:!0,hooks:null,pedantic:!1,renderer:null,silent:!1,tokenizer:null,walkTokens:null}}var Te=yo();function Ui(o){Te=o}var Je={exec:()=>null};function k(o,e=""){let t=typeof o=="string"?o:o.source,r={replace:(i,n)=>{let a=typeof n=="string"?n:n.source;return a=a.replace(j.caret,"$1"),t=t.replace(i,a),r},getRegex:()=>new RegExp(t,e)};return r}var Hs=(()=>{try{return!!new RegExp("(?<=1)(?<!1)")}catch{return!1}})(),j={codeRemoveIndent:/^(?: {1,4}| {0,3}\t)/gm,outputLinkReplace:/\\([\[\]])/g,indentCodeCompensation:/^(\s+)(?:```)/,beginningSpace:/^\s+/,endingHash:/#$/,startingSpaceChar:/^ /,endingSpaceChar:/ $/,nonSpaceChar:/[^ ]/,newLineCharGlobal:/\n/g,tabCharGlobal:/\t/g,multipleSpaceGlobal:/\s+/g,blankLine:/^[ \t]*$/,doubleBlankLine:/\n[ \t]*\n[ \t]*$/,blockquoteStart:/^ {0,3}>/,blockquoteSetextReplace:/\n {0,3}((?:=+|-+) *)(?=\n|$)/g,blockquoteSetextReplace2:/^ {0,3}>[ \t]?/gm,listReplaceTabs:/^\t+/,listReplaceNesting:/^ {1,4}(?=( {4})*[^ ])/g,listIsTask:/^\[[ xX]\] /,listReplaceTask:/^\[[ xX]\] +/,anyLine:/\n.*\n/,hrefBrackets:/^<(.*)>$/,tableDelimiter:/[:|]/,tableAlignChars:/^\||\| *$/g,tableRowBlankLine:/\n[ \t]*$/,tableAlignRight:/^ *-+: *$/,tableAlignCenter:/^ *:-+: *$/,tableAlignLeft:/^ *:-+ *$/,startATag:/^<a /i,endATag:/^<\/a>/i,startPreScriptTag:/^<(pre|code|kbd|script)(\s|>)/i,endPreScriptTag:/^<\/(pre|code|kbd|script)(\s|>)/i,startAngleBracket:/^</,endAngleBracket:/>$/,pedanticHrefTitle:/^([^'"]*[^\s])\s+(['"])(.*)\2/,unicodeAlphaNumeric:/[\p{L}\p{N}]/u,escapeTest:/[&<>"']/,escapeReplace:/[&<>"']/g,escapeTestNoEncode:/[<>"']|&(?!(#\d{1,7}|#[Xx][a-fA-F0-9]{1,6}|\w+);)/,escapeReplaceNoEncode:/[<>"']|&(?!(#\d{1,7}|#[Xx][a-fA-F0-9]{1,6}|\w+);)/g,unescapeTest:/&(#(?:\d+)|(?:#x[0-9A-Fa-f]+)|(?:\w+));?/ig,caret:/(^|[^\[])\^/g,percentDecode:/%25/g,findPipe:/\|/g,splitPipe:/ \|/,slashPipe:/\\\|/g,carriageReturn:/\r\n|\r/g,spaceLine:/^ +$/gm,notSpaceStart:/^\S*/,endingNewline:/\n$/,listItemRegex:o=>new RegExp(`^( {0,3}${o})((?:[	 ][^\\n]*)?(?:\\n|$))`),nextBulletRegex:o=>new RegExp(`^ {0,${Math.min(3,o-1)}}(?:[*+-]|\\d{1,9}[.)])((?:[ 	][^\\n]*)?(?:\\n|$))`),hrRegex:o=>new RegExp(`^ {0,${Math.min(3,o-1)}}((?:- *){3,}|(?:_ *){3,}|(?:\\* *){3,})(?:\\n+|$)`),fencesBeginRegex:o=>new RegExp(`^ {0,${Math.min(3,o-1)}}(?:\`\`\`|~~~)`),headingBeginRegex:o=>new RegExp(`^ {0,${Math.min(3,o-1)}}#`),htmlBeginRegex:o=>new RegExp(`^ {0,${Math.min(3,o-1)}}<(?:[a-z].*>|!--)`,"i")},Us=/^(?:[ \t]*(?:\n|$))+/,Vs=/^((?: {4}| {0,3}\t)[^\n]+(?:\n(?:[ \t]*(?:\n|$))*)?)+/,Ws=/^ {0,3}(`{3,}(?=[^`\n]*(?:\n|$))|~{3,})([^\n]*)(?:\n|$)(?:|([\s\S]*?)(?:\n|$))(?: {0,3}\1[~`]* *(?=\n|$)|$)/,dt=/^ {0,3}((?:-[\t ]*){3,}|(?:_[ \t]*){3,}|(?:\*[ \t]*){3,})(?:\n+|$)/,js=/^ {0,3}(#{1,6})(?=\s|$)(.*)(?:\n+|$)/,xo=/(?:[*+-]|\d{1,9}[.)])/,Vi=/^(?!bull |blockCode|fences|blockquote|heading|html|table)((?:.|\n(?!\s*?\n|bull |blockCode|fences|blockquote|heading|html|table))+?)\n {0,3}(=+|-+) *(?:\n+|$)/,Wi=k(Vi).replace(/bull/g,xo).replace(/blockCode/g,/(?: {4}| {0,3}\t)/).replace(/fences/g,/ {0,3}(?:`{3,}|~{3,})/).replace(/blockquote/g,/ {0,3}>/).replace(/heading/g,/ {0,3}#{1,6}/).replace(/html/g,/ {0,3}<[^\n>]+>\n/).replace(/\|table/g,"").getRegex(),Ks=k(Vi).replace(/bull/g,xo).replace(/blockCode/g,/(?: {4}| {0,3}\t)/).replace(/fences/g,/ {0,3}(?:`{3,}|~{3,})/).replace(/blockquote/g,/ {0,3}>/).replace(/heading/g,/ {0,3}#{1,6}/).replace(/html/g,/ {0,3}<[^\n>]+>\n/).replace(/table/g,/ {0,3}\|?(?:[:\- ]*\|)+[\:\- ]*\n/).getRegex(),_o=/^([^\n]+(?:\n(?!hr|heading|lheading|blockquote|fences|list|html|table| +\n)[^\n]+)*)/,Ys=/^[^\n]+/,wo=/(?!\s*\])(?:\\[\s\S]|[^\[\]\\])+/,Gs=k(/^ {0,3}\[(label)\]: *(?:\n[ \t]*)?([^<\s][^\s]*|<.*?>)(?:(?: +(?:\n[ \t]*)?| *\n[ \t]*)(title))? *(?:\n+|$)/).replace("label",wo).replace("title",/(?:"(?:\\"?|[^"\\])*"|'[^'\n]*(?:\n[^'\n]+)*\n?'|\([^()]*\))/).getRegex(),Xs=k(/^( {0,3}bull)([ \t][^\n]+?)?(?:\n|$)/).replace(/bull/g,xo).getRegex(),Gt="address|article|aside|base|basefont|blockquote|body|caption|center|col|colgroup|dd|details|dialog|dir|div|dl|dt|fieldset|figcaption|figure|footer|form|frame|frameset|h[1-6]|head|header|hr|html|iframe|legend|li|link|main|menu|menuitem|meta|nav|noframes|ol|optgroup|option|p|param|search|section|summary|table|tbody|td|tfoot|th|thead|title|tr|track|ul",ko=/<!--(?:-?>|[\s\S]*?(?:-->|$))/,Zs=k("^ {0,3}(?:<(script|pre|style|textarea)[\\s>][\\s\\S]*?(?:</\\1>[^\\n]*\\n+|$)|comment[^\\n]*(\\n+|$)|<\\?[\\s\\S]*?(?:\\?>\\n*|$)|<![A-Z][\\s\\S]*?(?:>\\n*|$)|<!\\[CDATA\\[[\\s\\S]*?(?:\\]\\]>\\n*|$)|</?(tag)(?: +|\\n|/?>)[\\s\\S]*?(?:(?:\\n[ 	]*)+\\n|$)|<(?!script|pre|style|textarea)([a-z][\\w-]*)(?:attribute)*? */?>(?=[ \\t]*(?:\\n|$))[\\s\\S]*?(?:(?:\\n[ 	]*)+\\n|$)|</(?!script|pre|style|textarea)[a-z][\\w-]*\\s*>(?=[ \\t]*(?:\\n|$))[\\s\\S]*?(?:(?:\\n[ 	]*)+\\n|$))","i").replace("comment",ko).replace("tag",Gt).replace("attribute",/ +[a-zA-Z:_][\w.:-]*(?: *= *"[^"\n]*"| *= *'[^'\n]*'| *= *[^\s"'=<>`]+)?/).getRegex(),ji=k(_o).replace("hr",dt).replace("heading"," {0,3}#{1,6}(?:\\s|$)").replace("|lheading","").replace("|table","").replace("blockquote"," {0,3}>").replace("fences"," {0,3}(?:`{3,}(?=[^`\\n]*\\n)|~{3,})[^\\n]*\\n").replace("list"," {0,3}(?:[*+-]|1[.)]) ").replace("html","</?(?:tag)(?: +|\\n|/?>)|<(?:script|pre|style|textarea|!--)").replace("tag",Gt).getRegex(),Qs=k(/^( {0,3}> ?(paragraph|[^\n]*)(?:\n|$))+/).replace("paragraph",ji).getRegex(),Eo={blockquote:Qs,code:Vs,def:Gs,fences:Ws,heading:js,hr:dt,html:Zs,lheading:Wi,list:Xs,newline:Us,paragraph:ji,table:Je,text:Ys},oi=k("^ *([^\\n ].*)\\n {0,3}((?:\\| *)?:?-+:? *(?:\\| *:?-+:? *)*(?:\\| *)?)(?:\\n((?:(?! *\\n|hr|heading|blockquote|code|fences|list|html).*(?:\\n|$))*)\\n*|$)").replace("hr",dt).replace("heading"," {0,3}#{1,6}(?:\\s|$)").replace("blockquote"," {0,3}>").replace("code","(?: {4}| {0,3}	)[^\\n]").replace("fences"," {0,3}(?:`{3,}(?=[^`\\n]*\\n)|~{3,})[^\\n]*\\n").replace("list"," {0,3}(?:[*+-]|1[.)]) ").replace("html","</?(?:tag)(?: +|\\n|/?>)|<(?:script|pre|style|textarea|!--)").replace("tag",Gt).getRegex(),Js={...Eo,lheading:Ks,table:oi,paragraph:k(_o).replace("hr",dt).replace("heading"," {0,3}#{1,6}(?:\\s|$)").replace("|lheading","").replace("table",oi).replace("blockquote"," {0,3}>").replace("fences"," {0,3}(?:`{3,}(?=[^`\\n]*\\n)|~{3,})[^\\n]*\\n").replace("list"," {0,3}(?:[*+-]|1[.)]) ").replace("html","</?(?:tag)(?: +|\\n|/?>)|<(?:script|pre|style|textarea|!--)").replace("tag",Gt).getRegex()},el={...Eo,html:k(`^ *(?:comment *(?:\\n|\\s*$)|<(tag)[\\s\\S]+?</\\1> *(?:\\n{2,}|\\s*$)|<tag(?:"[^"]*"|'[^']*'|\\s[^'"/>\\s]*)*?/?> *(?:\\n{2,}|\\s*$))`).replace("comment",ko).replace(/tag/g,"(?!(?:a|em|strong|small|s|cite|q|dfn|abbr|data|time|code|var|samp|kbd|sub|sup|i|b|u|mark|ruby|rt|rp|bdi|bdo|span|br|wbr|ins|del|img)\\b)\\w+(?!:|[^\\w\\s@]*@)\\b").getRegex(),def:/^ *\[([^\]]+)\]: *<?([^\s>]+)>?(?: +(["(][^\n]+[")]))? *(?:\n+|$)/,heading:/^(#{1,6})(.*)(?:\n+|$)/,fences:Je,lheading:/^(.+?)\n {0,3}(=+|-+) *(?:\n+|$)/,paragraph:k(_o).replace("hr",dt).replace("heading",` *#{1,6} *[^
]`).replace("lheading",Wi).replace("|table","").replace("blockquote"," {0,3}>").replace("|fences","").replace("|list","").replace("|html","").replace("|tag","").getRegex()},tl=/^\\([!"#$%&'()*+,\-./:;<=>?@\[\]\\^_`{|}~])/,rl=/^(`+)([^`]|[^`][\s\S]*?[^`])\1(?!`)/,Ki=/^( {2,}|\\)\n(?!\s*$)/,ol=/^(`+|[^`])(?:(?= {2,}\n)|[\s\S]*?(?:(?=[\\<!\[`*_]|\b_|$)|[^ ](?= {2,}\n)))/,Xt=/[\p{P}\p{S}]/u,$o=/[\s\p{P}\p{S}]/u,Yi=/[^\s\p{P}\p{S}]/u,il=k(/^((?![*_])punctSpace)/,"u").replace(/punctSpace/g,$o).getRegex(),Gi=/(?!~)[\p{P}\p{S}]/u,nl=/(?!~)[\s\p{P}\p{S}]/u,al=/(?:[^\s\p{P}\p{S}]|~)/u,sl=k(/link|precode-code|html/,"g").replace("link",/\[(?:[^\[\]`]|(?<a>`+)[^`]+\k<a>(?!`))*?\]\((?:\\[\s\S]|[^\\\(\)]|\((?:\\[\s\S]|[^\\\(\)])*\))*\)/).replace("precode-",Hs?"(?<!`)()":"(^^|[^`])").replace("code",/(?<b>`+)[^`]+\k<b>(?!`)/).replace("html",/<(?! )[^<>]*?>/).getRegex(),Xi=/^(?:\*+(?:((?!\*)punct)|[^\s*]))|^_+(?:((?!_)punct)|([^\s_]))/,ll=k(Xi,"u").replace(/punct/g,Xt).getRegex(),cl=k(Xi,"u").replace(/punct/g,Gi).getRegex(),Zi="^[^_*]*?__[^_*]*?\\*[^_*]*?(?=__)|[^*]+(?=[^*])|(?!\\*)punct(\\*+)(?=[\\s]|$)|notPunctSpace(\\*+)(?!\\*)(?=punctSpace|$)|(?!\\*)punctSpace(\\*+)(?=notPunctSpace)|[\\s](\\*+)(?!\\*)(?=punct)|(?!\\*)punct(\\*+)(?!\\*)(?=punct)|notPunctSpace(\\*+)(?=notPunctSpace)",dl=k(Zi,"gu").replace(/notPunctSpace/g,Yi).replace(/punctSpace/g,$o).replace(/punct/g,Xt).getRegex(),ul=k(Zi,"gu").replace(/notPunctSpace/g,al).replace(/punctSpace/g,nl).replace(/punct/g,Gi).getRegex(),hl=k("^[^_*]*?\\*\\*[^_*]*?_[^_*]*?(?=\\*\\*)|[^_]+(?=[^_])|(?!_)punct(_+)(?=[\\s]|$)|notPunctSpace(_+)(?!_)(?=punctSpace|$)|(?!_)punctSpace(_+)(?=notPunctSpace)|[\\s](_+)(?!_)(?=punct)|(?!_)punct(_+)(?!_)(?=punct)","gu").replace(/notPunctSpace/g,Yi).replace(/punctSpace/g,$o).replace(/punct/g,Xt).getRegex(),pl=k(/\\(punct)/,"gu").replace(/punct/g,Xt).getRegex(),ml=k(/^<(scheme:[^\s\x00-\x1f<>]*|email)>/).replace("scheme",/[a-zA-Z][a-zA-Z0-9+.-]{1,31}/).replace("email",/[a-zA-Z0-9.!#$%&'*+/=?^_`{|}~-]+(@)[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)+(?![-_])/).getRegex(),fl=k(ko).replace("(?:-->|$)","-->").getRegex(),vl=k("^comment|^</[a-zA-Z][\\w:-]*\\s*>|^<[a-zA-Z][\\w-]*(?:attribute)*?\\s*/?>|^<\\?[\\s\\S]*?\\?>|^<![a-zA-Z]+\\s[\\s\\S]*?>|^<!\\[CDATA\\[[\\s\\S]*?\\]\\]>").replace("comment",fl).replace("attribute",/\s+[a-zA-Z:_][\w.:-]*(?:\s*=\s*"[^"]*"|\s*=\s*'[^']*'|\s*=\s*[^\s"'=<>`]+)?/).getRegex(),Bt=/(?:\[(?:\\[\s\S]|[^\[\]\\])*\]|\\[\s\S]|`+[^`]*?`+(?!`)|[^\[\]\\`])*?/,gl=k(/^!?\[(label)\]\(\s*(href)(?:(?:[ \t]*(?:\n[ \t]*)?)(title))?\s*\)/).replace("label",Bt).replace("href",/<(?:\\.|[^\n<>\\])+>|[^ \t\n\x00-\x1f]*/).replace("title",/"(?:\\"?|[^"\\])*"|'(?:\\'?|[^'\\])*'|\((?:\\\)?|[^)\\])*\)/).getRegex(),Qi=k(/^!?\[(label)\]\[(ref)\]/).replace("label",Bt).replace("ref",wo).getRegex(),Ji=k(/^!?\[(ref)\](?:\[\])?/).replace("ref",wo).getRegex(),bl=k("reflink|nolink(?!\\()","g").replace("reflink",Qi).replace("nolink",Ji).getRegex(),ii=/[hH][tT][tT][pP][sS]?|[fF][tT][pP]/,Ao={_backpedal:Je,anyPunctuation:pl,autolink:ml,blockSkip:sl,br:Ki,code:rl,del:Je,emStrongLDelim:ll,emStrongRDelimAst:dl,emStrongRDelimUnd:hl,escape:tl,link:gl,nolink:Ji,punctuation:il,reflink:Qi,reflinkSearch:bl,tag:vl,text:ol,url:Je},yl={...Ao,link:k(/^!?\[(label)\]\((.*?)\)/).replace("label",Bt).getRegex(),reflink:k(/^!?\[(label)\]\s*\[([^\]]*)\]/).replace("label",Bt).getRegex()},Vr={...Ao,emStrongRDelimAst:ul,emStrongLDelim:cl,url:k(/^((?:protocol):\/\/|www\.)(?:[a-zA-Z0-9\-]+\.?)+[^\s<]*|^email/).replace("protocol",ii).replace("email",/[A-Za-z0-9._+-]+(@)[a-zA-Z0-9-_]+(?:\.[a-zA-Z0-9-_]*[a-zA-Z0-9])+(?![-_])/).getRegex(),_backpedal:/(?:[^?!.,:;*_'"~()&]+|\([^)]*\)|&(?![a-zA-Z0-9]+;$)|[?!.,:;*_'"~)]+(?!$))+/,del:/^(~~?)(?=[^\s~])((?:\\[\s\S]|[^\\])*?(?:\\[\s\S]|[^\s~\\]))\1(?=[^~]|$)/,text:k(/^([`~]+|[^`~])(?:(?= {2,}\n)|(?=[a-zA-Z0-9.!#$%&'*+\/=?_`{\|}~-]+@)|[\s\S]*?(?:(?=[\\<!\[`*~_]|\b_|protocol:\/\/|www\.|$)|[^ ](?= {2,}\n)|[^a-zA-Z0-9.!#$%&'*+\/=?_`{\|}~-](?=[a-zA-Z0-9.!#$%&'*+\/=?_`{\|}~-]+@)))/).replace("protocol",ii).getRegex()},xl={...Vr,br:k(Ki).replace("{2,}","*").getRegex(),text:k(Vr.text).replace("\\b_","\\b_| {2,}\\n").replace(/\{2,\}/g,"*").getRegex()},Ct={normal:Eo,gfm:Js,pedantic:el},qe={normal:Ao,gfm:Vr,breaks:xl,pedantic:yl},_l={"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"},ni=o=>_l[o];function ne(o,e){if(e){if(j.escapeTest.test(o))return o.replace(j.escapeReplace,ni)}else if(j.escapeTestNoEncode.test(o))return o.replace(j.escapeReplaceNoEncode,ni);return o}function ai(o){try{o=encodeURI(o).replace(j.percentDecode,"%")}catch{return null}return o}function si(o,e){let t=o.replace(j.findPipe,(n,a,s)=>{let l=!1,u=a;for(;--u>=0&&s[u]==="\\";)l=!l;return l?"|":" |"}),r=t.split(j.splitPipe),i=0;if(r[0].trim()||r.shift(),r.length>0&&!r.at(-1)?.trim()&&r.pop(),e)if(r.length>e)r.splice(e);else for(;r.length<e;)r.push("");for(;i<r.length;i++)r[i]=r[i].trim().replace(j.slashPipe,"|");return r}function He(o,e,t){let r=o.length;if(r===0)return"";let i=0;for(;i<r&&o.charAt(r-i-1)===e;)i++;return o.slice(0,r-i)}function wl(o,e){if(o.indexOf(e[1])===-1)return-1;let t=0;for(let r=0;r<o.length;r++)if(o[r]==="\\")r++;else if(o[r]===e[0])t++;else if(o[r]===e[1]&&(t--,t<0))return r;return t>0?-2:-1}function li(o,e,t,r,i){let n=e.href,a=e.title||null,s=o[1].replace(i.other.outputLinkReplace,"$1");r.state.inLink=!0;let l={type:o[0].charAt(0)==="!"?"image":"link",raw:t,href:n,title:a,text:s,tokens:r.inlineTokens(s)};return r.state.inLink=!1,l}function kl(o,e,t){let r=o.match(t.other.indentCodeCompensation);if(r===null)return e;let i=r[1];return e.split(`
`).map(n=>{let a=n.match(t.other.beginningSpace);if(a===null)return n;let[s]=a;return s.length>=i.length?n.slice(i.length):n}).join(`
`)}var Mt=class{options;rules;lexer;constructor(o){this.options=o||Te}space(o){let e=this.rules.block.newline.exec(o);if(e&&e[0].length>0)return{type:"space",raw:e[0]}}code(o){let e=this.rules.block.code.exec(o);if(e){let t=e[0].replace(this.rules.other.codeRemoveIndent,"");return{type:"code",raw:e[0],codeBlockStyle:"indented",text:this.options.pedantic?t:He(t,`
`)}}}fences(o){let e=this.rules.block.fences.exec(o);if(e){let t=e[0],r=kl(t,e[3]||"",this.rules);return{type:"code",raw:t,lang:e[2]?e[2].trim().replace(this.rules.inline.anyPunctuation,"$1"):e[2],text:r}}}heading(o){let e=this.rules.block.heading.exec(o);if(e){let t=e[2].trim();if(this.rules.other.endingHash.test(t)){let r=He(t,"#");(this.options.pedantic||!r||this.rules.other.endingSpaceChar.test(r))&&(t=r.trim())}return{type:"heading",raw:e[0],depth:e[1].length,text:t,tokens:this.lexer.inline(t)}}}hr(o){let e=this.rules.block.hr.exec(o);if(e)return{type:"hr",raw:He(e[0],`
`)}}blockquote(o){let e=this.rules.block.blockquote.exec(o);if(e){let t=He(e[0],`
`).split(`
`),r="",i="",n=[];for(;t.length>0;){let a=!1,s=[],l;for(l=0;l<t.length;l++)if(this.rules.other.blockquoteStart.test(t[l]))s.push(t[l]),a=!0;else if(!a)s.push(t[l]);else break;t=t.slice(l);let u=s.join(`
`),d=u.replace(this.rules.other.blockquoteSetextReplace,`
    $1`).replace(this.rules.other.blockquoteSetextReplace2,"");r=r?`${r}
${u}`:u,i=i?`${i}
${d}`:d;let p=this.lexer.state.top;if(this.lexer.state.top=!0,this.lexer.blockTokens(d,n,!0),this.lexer.state.top=p,t.length===0)break;let m=n.at(-1);if(m?.type==="code")break;if(m?.type==="blockquote"){let v=m,g=v.raw+`
`+t.join(`
`),b=this.blockquote(g);n[n.length-1]=b,r=r.substring(0,r.length-v.raw.length)+b.raw,i=i.substring(0,i.length-v.text.length)+b.text;break}else if(m?.type==="list"){let v=m,g=v.raw+`
`+t.join(`
`),b=this.list(g);n[n.length-1]=b,r=r.substring(0,r.length-m.raw.length)+b.raw,i=i.substring(0,i.length-v.raw.length)+b.raw,t=g.substring(n.at(-1).raw.length).split(`
`);continue}}return{type:"blockquote",raw:r,tokens:n,text:i}}}list(o){let e=this.rules.block.list.exec(o);if(e){let t=e[1].trim(),r=t.length>1,i={type:"list",raw:"",ordered:r,start:r?+t.slice(0,-1):"",loose:!1,items:[]};t=r?`\\d{1,9}\\${t.slice(-1)}`:`\\${t}`,this.options.pedantic&&(t=r?t:"[*+-]");let n=this.rules.other.listItemRegex(t),a=!1;for(;o;){let l=!1,u="",d="";if(!(e=n.exec(o))||this.rules.block.hr.test(o))break;u=e[0],o=o.substring(u.length);let p=e[2].split(`
`,1)[0].replace(this.rules.other.listReplaceTabs,T=>" ".repeat(3*T.length)),m=o.split(`
`,1)[0],v=!p.trim(),g=0;if(this.options.pedantic?(g=2,d=p.trimStart()):v?g=e[1].length+1:(g=e[2].search(this.rules.other.nonSpaceChar),g=g>4?1:g,d=p.slice(g),g+=e[1].length),v&&this.rules.other.blankLine.test(m)&&(u+=m+`
`,o=o.substring(m.length+1),l=!0),!l){let T=this.rules.other.nextBulletRegex(g),E=this.rules.other.hrRegex(g),z=this.rules.other.fencesBeginRegex(g),N=this.rules.other.headingBeginRegex(g),R=this.rules.other.htmlBeginRegex(g);for(;o;){let X=o.split(`
`,1)[0],K;if(m=X,this.options.pedantic?(m=m.replace(this.rules.other.listReplaceNesting,"  "),K=m):K=m.replace(this.rules.other.tabCharGlobal,"    "),z.test(m)||N.test(m)||R.test(m)||T.test(m)||E.test(m))break;if(K.search(this.rules.other.nonSpaceChar)>=g||!m.trim())d+=`
`+K.slice(g);else{if(v||p.replace(this.rules.other.tabCharGlobal,"    ").search(this.rules.other.nonSpaceChar)>=4||z.test(p)||N.test(p)||E.test(p))break;d+=`
`+m}!v&&!m.trim()&&(v=!0),u+=X+`
`,o=o.substring(X.length+1),p=K.slice(g)}}i.loose||(a?i.loose=!0:this.rules.other.doubleBlankLine.test(u)&&(a=!0));let b=null,A;this.options.gfm&&(b=this.rules.other.listIsTask.exec(d),b&&(A=b[0]!=="[ ] ",d=d.replace(this.rules.other.listReplaceTask,""))),i.items.push({type:"list_item",raw:u,task:!!b,checked:A,loose:!1,text:d,tokens:[]}),i.raw+=u}let s=i.items.at(-1);if(s)s.raw=s.raw.trimEnd(),s.text=s.text.trimEnd();else return;i.raw=i.raw.trimEnd();for(let l=0;l<i.items.length;l++)if(this.lexer.state.top=!1,i.items[l].tokens=this.lexer.blockTokens(i.items[l].text,[]),!i.loose){let u=i.items[l].tokens.filter(p=>p.type==="space"),d=u.length>0&&u.some(p=>this.rules.other.anyLine.test(p.raw));i.loose=d}if(i.loose)for(let l=0;l<i.items.length;l++)i.items[l].loose=!0;return i}}html(o){let e=this.rules.block.html.exec(o);if(e)return{type:"html",block:!0,raw:e[0],pre:e[1]==="pre"||e[1]==="script"||e[1]==="style",text:e[0]}}def(o){let e=this.rules.block.def.exec(o);if(e){let t=e[1].toLowerCase().replace(this.rules.other.multipleSpaceGlobal," "),r=e[2]?e[2].replace(this.rules.other.hrefBrackets,"$1").replace(this.rules.inline.anyPunctuation,"$1"):"",i=e[3]?e[3].substring(1,e[3].length-1).replace(this.rules.inline.anyPunctuation,"$1"):e[3];return{type:"def",tag:t,raw:e[0],href:r,title:i}}}table(o){let e=this.rules.block.table.exec(o);if(!e||!this.rules.other.tableDelimiter.test(e[2]))return;let t=si(e[1]),r=e[2].replace(this.rules.other.tableAlignChars,"").split("|"),i=e[3]?.trim()?e[3].replace(this.rules.other.tableRowBlankLine,"").split(`
`):[],n={type:"table",raw:e[0],header:[],align:[],rows:[]};if(t.length===r.length){for(let a of r)this.rules.other.tableAlignRight.test(a)?n.align.push("right"):this.rules.other.tableAlignCenter.test(a)?n.align.push("center"):this.rules.other.tableAlignLeft.test(a)?n.align.push("left"):n.align.push(null);for(let a=0;a<t.length;a++)n.header.push({text:t[a],tokens:this.lexer.inline(t[a]),header:!0,align:n.align[a]});for(let a of i)n.rows.push(si(a,n.header.length).map((s,l)=>({text:s,tokens:this.lexer.inline(s),header:!1,align:n.align[l]})));return n}}lheading(o){let e=this.rules.block.lheading.exec(o);if(e)return{type:"heading",raw:e[0],depth:e[2].charAt(0)==="="?1:2,text:e[1],tokens:this.lexer.inline(e[1])}}paragraph(o){let e=this.rules.block.paragraph.exec(o);if(e){let t=e[1].charAt(e[1].length-1)===`
`?e[1].slice(0,-1):e[1];return{type:"paragraph",raw:e[0],text:t,tokens:this.lexer.inline(t)}}}text(o){let e=this.rules.block.text.exec(o);if(e)return{type:"text",raw:e[0],text:e[0],tokens:this.lexer.inline(e[0])}}escape(o){let e=this.rules.inline.escape.exec(o);if(e)return{type:"escape",raw:e[0],text:e[1]}}tag(o){let e=this.rules.inline.tag.exec(o);if(e)return!this.lexer.state.inLink&&this.rules.other.startATag.test(e[0])?this.lexer.state.inLink=!0:this.lexer.state.inLink&&this.rules.other.endATag.test(e[0])&&(this.lexer.state.inLink=!1),!this.lexer.state.inRawBlock&&this.rules.other.startPreScriptTag.test(e[0])?this.lexer.state.inRawBlock=!0:this.lexer.state.inRawBlock&&this.rules.other.endPreScriptTag.test(e[0])&&(this.lexer.state.inRawBlock=!1),{type:"html",raw:e[0],inLink:this.lexer.state.inLink,inRawBlock:this.lexer.state.inRawBlock,block:!1,text:e[0]}}link(o){let e=this.rules.inline.link.exec(o);if(e){let t=e[2].trim();if(!this.options.pedantic&&this.rules.other.startAngleBracket.test(t)){if(!this.rules.other.endAngleBracket.test(t))return;let n=He(t.slice(0,-1),"\\");if((t.length-n.length)%2===0)return}else{let n=wl(e[2],"()");if(n===-2)return;if(n>-1){let a=(e[0].indexOf("!")===0?5:4)+e[1].length+n;e[2]=e[2].substring(0,n),e[0]=e[0].substring(0,a).trim(),e[3]=""}}let r=e[2],i="";if(this.options.pedantic){let n=this.rules.other.pedanticHrefTitle.exec(r);n&&(r=n[1],i=n[3])}else i=e[3]?e[3].slice(1,-1):"";return r=r.trim(),this.rules.other.startAngleBracket.test(r)&&(this.options.pedantic&&!this.rules.other.endAngleBracket.test(t)?r=r.slice(1):r=r.slice(1,-1)),li(e,{href:r&&r.replace(this.rules.inline.anyPunctuation,"$1"),title:i&&i.replace(this.rules.inline.anyPunctuation,"$1")},e[0],this.lexer,this.rules)}}reflink(o,e){let t;if((t=this.rules.inline.reflink.exec(o))||(t=this.rules.inline.nolink.exec(o))){let r=(t[2]||t[1]).replace(this.rules.other.multipleSpaceGlobal," "),i=e[r.toLowerCase()];if(!i){let n=t[0].charAt(0);return{type:"text",raw:n,text:n}}return li(t,i,t[0],this.lexer,this.rules)}}emStrong(o,e,t=""){let r=this.rules.inline.emStrongLDelim.exec(o);if(!(!r||r[3]&&t.match(this.rules.other.unicodeAlphaNumeric))&&(!(r[1]||r[2])||!t||this.rules.inline.punctuation.exec(t))){let i=[...r[0]].length-1,n,a,s=i,l=0,u=r[0][0]==="*"?this.rules.inline.emStrongRDelimAst:this.rules.inline.emStrongRDelimUnd;for(u.lastIndex=0,e=e.slice(-1*o.length+i);(r=u.exec(e))!=null;){if(n=r[1]||r[2]||r[3]||r[4]||r[5]||r[6],!n)continue;if(a=[...n].length,r[3]||r[4]){s+=a;continue}else if((r[5]||r[6])&&i%3&&!((i+a)%3)){l+=a;continue}if(s-=a,s>0)continue;a=Math.min(a,a+s+l);let d=[...r[0]][0].length,p=o.slice(0,i+r.index+d+a);if(Math.min(i,a)%2){let v=p.slice(1,-1);return{type:"em",raw:p,text:v,tokens:this.lexer.inlineTokens(v)}}let m=p.slice(2,-2);return{type:"strong",raw:p,text:m,tokens:this.lexer.inlineTokens(m)}}}}codespan(o){let e=this.rules.inline.code.exec(o);if(e){let t=e[2].replace(this.rules.other.newLineCharGlobal," "),r=this.rules.other.nonSpaceChar.test(t),i=this.rules.other.startingSpaceChar.test(t)&&this.rules.other.endingSpaceChar.test(t);return r&&i&&(t=t.substring(1,t.length-1)),{type:"codespan",raw:e[0],text:t}}}br(o){let e=this.rules.inline.br.exec(o);if(e)return{type:"br",raw:e[0]}}del(o){let e=this.rules.inline.del.exec(o);if(e)return{type:"del",raw:e[0],text:e[2],tokens:this.lexer.inlineTokens(e[2])}}autolink(o){let e=this.rules.inline.autolink.exec(o);if(e){let t,r;return e[2]==="@"?(t=e[1],r="mailto:"+t):(t=e[1],r=t),{type:"link",raw:e[0],text:t,href:r,tokens:[{type:"text",raw:t,text:t}]}}}url(o){let e;if(e=this.rules.inline.url.exec(o)){let t,r;if(e[2]==="@")t=e[0],r="mailto:"+t;else{let i;do i=e[0],e[0]=this.rules.inline._backpedal.exec(e[0])?.[0]??"";while(i!==e[0]);t=e[0],e[1]==="www."?r="http://"+e[0]:r=e[0]}return{type:"link",raw:e[0],text:t,href:r,tokens:[{type:"text",raw:t,text:t}]}}}inlineText(o){let e=this.rules.inline.text.exec(o);if(e){let t=this.lexer.state.inRawBlock;return{type:"text",raw:e[0],text:e[0],escaped:t}}}},te=class Wr{tokens;options;state;tokenizer;inlineQueue;constructor(e){this.tokens=[],this.tokens.links=Object.create(null),this.options=e||Te,this.options.tokenizer=this.options.tokenizer||new Mt,this.tokenizer=this.options.tokenizer,this.tokenizer.options=this.options,this.tokenizer.lexer=this,this.inlineQueue=[],this.state={inLink:!1,inRawBlock:!1,top:!0};let t={other:j,block:Ct.normal,inline:qe.normal};this.options.pedantic?(t.block=Ct.pedantic,t.inline=qe.pedantic):this.options.gfm&&(t.block=Ct.gfm,this.options.breaks?t.inline=qe.breaks:t.inline=qe.gfm),this.tokenizer.rules=t}static get rules(){return{block:Ct,inline:qe}}static lex(e,t){return new Wr(t).lex(e)}static lexInline(e,t){return new Wr(t).inlineTokens(e)}lex(e){e=e.replace(j.carriageReturn,`
`),this.blockTokens(e,this.tokens);for(let t=0;t<this.inlineQueue.length;t++){let r=this.inlineQueue[t];this.inlineTokens(r.src,r.tokens)}return this.inlineQueue=[],this.tokens}blockTokens(e,t=[],r=!1){for(this.options.pedantic&&(e=e.replace(j.tabCharGlobal,"    ").replace(j.spaceLine,""));e;){let i;if(this.options.extensions?.block?.some(a=>(i=a.call({lexer:this},e,t))?(e=e.substring(i.raw.length),t.push(i),!0):!1))continue;if(i=this.tokenizer.space(e)){e=e.substring(i.raw.length);let a=t.at(-1);i.raw.length===1&&a!==void 0?a.raw+=`
`:t.push(i);continue}if(i=this.tokenizer.code(e)){e=e.substring(i.raw.length);let a=t.at(-1);a?.type==="paragraph"||a?.type==="text"?(a.raw+=(a.raw.endsWith(`
`)?"":`
`)+i.raw,a.text+=`
`+i.text,this.inlineQueue.at(-1).src=a.text):t.push(i);continue}if(i=this.tokenizer.fences(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.heading(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.hr(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.blockquote(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.list(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.html(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.def(e)){e=e.substring(i.raw.length);let a=t.at(-1);a?.type==="paragraph"||a?.type==="text"?(a.raw+=(a.raw.endsWith(`
`)?"":`
`)+i.raw,a.text+=`
`+i.raw,this.inlineQueue.at(-1).src=a.text):this.tokens.links[i.tag]||(this.tokens.links[i.tag]={href:i.href,title:i.title},t.push(i));continue}if(i=this.tokenizer.table(e)){e=e.substring(i.raw.length),t.push(i);continue}if(i=this.tokenizer.lheading(e)){e=e.substring(i.raw.length),t.push(i);continue}let n=e;if(this.options.extensions?.startBlock){let a=1/0,s=e.slice(1),l;this.options.extensions.startBlock.forEach(u=>{l=u.call({lexer:this},s),typeof l=="number"&&l>=0&&(a=Math.min(a,l))}),a<1/0&&a>=0&&(n=e.substring(0,a+1))}if(this.state.top&&(i=this.tokenizer.paragraph(n))){let a=t.at(-1);r&&a?.type==="paragraph"?(a.raw+=(a.raw.endsWith(`
`)?"":`
`)+i.raw,a.text+=`
`+i.text,this.inlineQueue.pop(),this.inlineQueue.at(-1).src=a.text):t.push(i),r=n.length!==e.length,e=e.substring(i.raw.length);continue}if(i=this.tokenizer.text(e)){e=e.substring(i.raw.length);let a=t.at(-1);a?.type==="text"?(a.raw+=(a.raw.endsWith(`
`)?"":`
`)+i.raw,a.text+=`
`+i.text,this.inlineQueue.pop(),this.inlineQueue.at(-1).src=a.text):t.push(i);continue}if(e){let a="Infinite loop on byte: "+e.charCodeAt(0);if(this.options.silent){console.error(a);break}else throw new Error(a)}}return this.state.top=!0,t}inline(e,t=[]){return this.inlineQueue.push({src:e,tokens:t}),t}inlineTokens(e,t=[]){let r=e,i=null;if(this.tokens.links){let l=Object.keys(this.tokens.links);if(l.length>0)for(;(i=this.tokenizer.rules.inline.reflinkSearch.exec(r))!=null;)l.includes(i[0].slice(i[0].lastIndexOf("[")+1,-1))&&(r=r.slice(0,i.index)+"["+"a".repeat(i[0].length-2)+"]"+r.slice(this.tokenizer.rules.inline.reflinkSearch.lastIndex))}for(;(i=this.tokenizer.rules.inline.anyPunctuation.exec(r))!=null;)r=r.slice(0,i.index)+"++"+r.slice(this.tokenizer.rules.inline.anyPunctuation.lastIndex);let n;for(;(i=this.tokenizer.rules.inline.blockSkip.exec(r))!=null;)n=i[2]?i[2].length:0,r=r.slice(0,i.index+n)+"["+"a".repeat(i[0].length-n-2)+"]"+r.slice(this.tokenizer.rules.inline.blockSkip.lastIndex);r=this.options.hooks?.emStrongMask?.call({lexer:this},r)??r;let a=!1,s="";for(;e;){a||(s=""),a=!1;let l;if(this.options.extensions?.inline?.some(d=>(l=d.call({lexer:this},e,t))?(e=e.substring(l.raw.length),t.push(l),!0):!1))continue;if(l=this.tokenizer.escape(e)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.tag(e)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.link(e)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.reflink(e,this.tokens.links)){e=e.substring(l.raw.length);let d=t.at(-1);l.type==="text"&&d?.type==="text"?(d.raw+=l.raw,d.text+=l.text):t.push(l);continue}if(l=this.tokenizer.emStrong(e,r,s)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.codespan(e)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.br(e)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.del(e)){e=e.substring(l.raw.length),t.push(l);continue}if(l=this.tokenizer.autolink(e)){e=e.substring(l.raw.length),t.push(l);continue}if(!this.state.inLink&&(l=this.tokenizer.url(e))){e=e.substring(l.raw.length),t.push(l);continue}let u=e;if(this.options.extensions?.startInline){let d=1/0,p=e.slice(1),m;this.options.extensions.startInline.forEach(v=>{m=v.call({lexer:this},p),typeof m=="number"&&m>=0&&(d=Math.min(d,m))}),d<1/0&&d>=0&&(u=e.substring(0,d+1))}if(l=this.tokenizer.inlineText(u)){e=e.substring(l.raw.length),l.raw.slice(-1)!=="_"&&(s=l.raw.slice(-1)),a=!0;let d=t.at(-1);d?.type==="text"?(d.raw+=l.raw,d.text+=l.text):t.push(l);continue}if(e){let d="Infinite loop on byte: "+e.charCodeAt(0);if(this.options.silent){console.error(d);break}else throw new Error(d)}}return t}},Dt=class{options;parser;constructor(o){this.options=o||Te}space(o){return""}code({text:o,lang:e,escaped:t}){let r=(e||"").match(j.notSpaceStart)?.[0],i=o.replace(j.endingNewline,"")+`
`;return r?'<pre><code class="language-'+ne(r)+'">'+(t?i:ne(i,!0))+`</code></pre>
`:"<pre><code>"+(t?i:ne(i,!0))+`</code></pre>
`}blockquote({tokens:o}){return`<blockquote>
${this.parser.parse(o)}</blockquote>
`}html({text:o}){return o}def(o){return""}heading({tokens:o,depth:e}){return`<h${e}>${this.parser.parseInline(o)}</h${e}>
`}hr(o){return`<hr>
`}list(o){let e=o.ordered,t=o.start,r="";for(let a=0;a<o.items.length;a++){let s=o.items[a];r+=this.listitem(s)}let i=e?"ol":"ul",n=e&&t!==1?' start="'+t+'"':"";return"<"+i+n+`>
`+r+"</"+i+`>
`}listitem(o){let e="";if(o.task){let t=this.checkbox({checked:!!o.checked});o.loose?o.tokens[0]?.type==="paragraph"?(o.tokens[0].text=t+" "+o.tokens[0].text,o.tokens[0].tokens&&o.tokens[0].tokens.length>0&&o.tokens[0].tokens[0].type==="text"&&(o.tokens[0].tokens[0].text=t+" "+ne(o.tokens[0].tokens[0].text),o.tokens[0].tokens[0].escaped=!0)):o.tokens.unshift({type:"text",raw:t+" ",text:t+" ",escaped:!0}):e+=t+" "}return e+=this.parser.parse(o.tokens,!!o.loose),`<li>${e}</li>
`}checkbox({checked:o}){return"<input "+(o?'checked="" ':"")+'disabled="" type="checkbox">'}paragraph({tokens:o}){return`<p>${this.parser.parseInline(o)}</p>
`}table(o){let e="",t="";for(let i=0;i<o.header.length;i++)t+=this.tablecell(o.header[i]);e+=this.tablerow({text:t});let r="";for(let i=0;i<o.rows.length;i++){let n=o.rows[i];t="";for(let a=0;a<n.length;a++)t+=this.tablecell(n[a]);r+=this.tablerow({text:t})}return r&&(r=`<tbody>${r}</tbody>`),`<table>
<thead>
`+e+`</thead>
`+r+`</table>
`}tablerow({text:o}){return`<tr>
${o}</tr>
`}tablecell(o){let e=this.parser.parseInline(o.tokens),t=o.header?"th":"td";return(o.align?`<${t} align="${o.align}">`:`<${t}>`)+e+`</${t}>
`}strong({tokens:o}){return`<strong>${this.parser.parseInline(o)}</strong>`}em({tokens:o}){return`<em>${this.parser.parseInline(o)}</em>`}codespan({text:o}){return`<code>${ne(o,!0)}</code>`}br(o){return"<br>"}del({tokens:o}){return`<del>${this.parser.parseInline(o)}</del>`}link({href:o,title:e,tokens:t}){let r=this.parser.parseInline(t),i=ai(o);if(i===null)return r;o=i;let n='<a href="'+o+'"';return e&&(n+=' title="'+ne(e)+'"'),n+=">"+r+"</a>",n}image({href:o,title:e,text:t,tokens:r}){r&&(t=this.parser.parseInline(r,this.parser.textRenderer));let i=ai(o);if(i===null)return ne(t);o=i;let n=`<img src="${o}" alt="${t}"`;return e&&(n+=` title="${ne(e)}"`),n+=">",n}text(o){return"tokens"in o&&o.tokens?this.parser.parseInline(o.tokens):"escaped"in o&&o.escaped?o.text:ne(o.text)}},Co=class{strong({text:o}){return o}em({text:o}){return o}codespan({text:o}){return o}del({text:o}){return o}html({text:o}){return o}text({text:o}){return o}link({text:o}){return""+o}image({text:o}){return""+o}br(){return""}},re=class jr{options;renderer;textRenderer;constructor(e){this.options=e||Te,this.options.renderer=this.options.renderer||new Dt,this.renderer=this.options.renderer,this.renderer.options=this.options,this.renderer.parser=this,this.textRenderer=new Co}static parse(e,t){return new jr(t).parse(e)}static parseInline(e,t){return new jr(t).parseInline(e)}parse(e,t=!0){let r="";for(let i=0;i<e.length;i++){let n=e[i];if(this.options.extensions?.renderers?.[n.type]){let s=n,l=this.options.extensions.renderers[s.type].call({parser:this},s);if(l!==!1||!["space","hr","heading","code","table","blockquote","list","html","def","paragraph","text"].includes(s.type)){r+=l||"";continue}}let a=n;switch(a.type){case"space":{r+=this.renderer.space(a);continue}case"hr":{r+=this.renderer.hr(a);continue}case"heading":{r+=this.renderer.heading(a);continue}case"code":{r+=this.renderer.code(a);continue}case"table":{r+=this.renderer.table(a);continue}case"blockquote":{r+=this.renderer.blockquote(a);continue}case"list":{r+=this.renderer.list(a);continue}case"html":{r+=this.renderer.html(a);continue}case"def":{r+=this.renderer.def(a);continue}case"paragraph":{r+=this.renderer.paragraph(a);continue}case"text":{let s=a,l=this.renderer.text(s);for(;i+1<e.length&&e[i+1].type==="text";)s=e[++i],l+=`
Please report this to https://github.com/markedjs/`+this.renderer.text(s);t?r+=this.renderer.paragraph({type:"paragraph",raw:l,text:l,tokens:[{type:"text",raw:l,text:l,escaped:!0}]}):r+=l;continue}default:{let s='Token with "'+a.type+'" type was not found.';if(this.options.silent)return console.error(s),"";throw new Error(s)}}}return r}parseInline(e,t=this.renderer){let r="";for(let i=0;i<e.length;i++){let n=e[i];if(this.options.extensions?.renderers?.[n.type]){let s=this.options.extensions.renderers[n.type].call({parser:this},n);if(s!==!1||!["escape","html","link","image","strong","em","codespan","br","del","text"].includes(n.type)){r+=s||"";continue}}let a=n;switch(a.type){case"escape":{r+=t.text(a);break}case"html":{r+=t.html(a);break}case"link":{r+=t.link(a);break}case"image":{r+=t.image(a);break}case"strong":{r+=t.strong(a);break}case"em":{r+=t.em(a);break}case"codespan":{r+=t.codespan(a);break}case"br":{r+=t.br(a);break}case"del":{r+=t.del(a);break}case"text":{r+=t.text(a);break}default:{let s='Token with "'+a.type+'" type was not found.';if(this.options.silent)return console.error(s),"";throw new Error(s)}}}return r}},Ve=class{options;block;constructor(o){this.options=o||Te}static passThroughHooks=new Set(["preprocess","postprocess","processAllTokens","emStrongMask"]);static passThroughHooksRespectAsync=new Set(["preprocess","postprocess","processAllTokens"]);preprocess(o){return o}postprocess(o){return o}processAllTokens(o){return o}emStrongMask(o){return o}provideLexer(){return this.block?te.lex:te.lexInline}provideParser(){return this.block?re.parse:re.parseInline}},El=class{defaults=yo();options=this.setOptions;parse=this.parseMarkdown(!0);parseInline=this.parseMarkdown(!1);Parser=re;Renderer=Dt;TextRenderer=Co;Lexer=te;Tokenizer=Mt;Hooks=Ve;constructor(...o){this.use(...o)}walkTokens(o,e){let t=[];for(let r of o)switch(t=t.concat(e.call(this,r)),r.type){case"table":{let i=r;for(let n of i.header)t=t.concat(this.walkTokens(n.tokens,e));for(let n of i.rows)for(let a of n)t=t.concat(this.walkTokens(a.tokens,e));break}case"list":{let i=r;t=t.concat(this.walkTokens(i.items,e));break}default:{let i=r;this.defaults.extensions?.childTokens?.[i.type]?this.defaults.extensions.childTokens[i.type].forEach(n=>{let a=i[n].flat(1/0);t=t.concat(this.walkTokens(a,e))}):i.tokens&&(t=t.concat(this.walkTokens(i.tokens,e)))}}return t}use(...o){let e=this.defaults.extensions||{renderers:{},childTokens:{}};return o.forEach(t=>{let r={...t};if(r.async=this.defaults.async||r.async||!1,t.extensions&&(t.extensions.forEach(i=>{if(!i.name)throw new Error("extension name required");if("renderer"in i){let n=e.renderers[i.name];n?e.renderers[i.name]=function(...a){let s=i.renderer.apply(this,a);return s===!1&&(s=n.apply(this,a)),s}:e.renderers[i.name]=i.renderer}if("tokenizer"in i){if(!i.level||i.level!=="block"&&i.level!=="inline")throw new Error("extension level must be 'block' or 'inline'");let n=e[i.level];n?n.unshift(i.tokenizer):e[i.level]=[i.tokenizer],i.start&&(i.level==="block"?e.startBlock?e.startBlock.push(i.start):e.startBlock=[i.start]:i.level==="inline"&&(e.startInline?e.startInline.push(i.start):e.startInline=[i.start]))}"childTokens"in i&&i.childTokens&&(e.childTokens[i.name]=i.childTokens)}),r.extensions=e),t.renderer){let i=this.defaults.renderer||new Dt(this.defaults);for(let n in t.renderer){if(!(n in i))throw new Error(`renderer '${n}' does not exist`);if(["options","parser"].includes(n))continue;let a=n,s=t.renderer[a],l=i[a];i[a]=(...u)=>{let d=s.apply(i,u);return d===!1&&(d=l.apply(i,u)),d||""}}r.renderer=i}if(t.tokenizer){let i=this.defaults.tokenizer||new Mt(this.defaults);for(let n in t.tokenizer){if(!(n in i))throw new Error(`tokenizer '${n}' does not exist`);if(["options","rules","lexer"].includes(n))continue;let a=n,s=t.tokenizer[a],l=i[a];i[a]=(...u)=>{let d=s.apply(i,u);return d===!1&&(d=l.apply(i,u)),d}}r.tokenizer=i}if(t.hooks){let i=this.defaults.hooks||new Ve;for(let n in t.hooks){if(!(n in i))throw new Error(`hook '${n}' does not exist`);if(["options","block"].includes(n))continue;let a=n,s=t.hooks[a],l=i[a];Ve.passThroughHooks.has(n)?i[a]=u=>{if(this.defaults.async&&Ve.passThroughHooksRespectAsync.has(n))return(async()=>{let p=await s.call(i,u);return l.call(i,p)})();let d=s.call(i,u);return l.call(i,d)}:i[a]=(...u)=>{if(this.defaults.async)return(async()=>{let p=await s.apply(i,u);return p===!1&&(p=await l.apply(i,u)),p})();let d=s.apply(i,u);return d===!1&&(d=l.apply(i,u)),d}}r.hooks=i}if(t.walkTokens){let i=this.defaults.walkTokens,n=t.walkTokens;r.walkTokens=function(a){let s=[];return s.push(n.call(this,a)),i&&(s=s.concat(i.call(this,a))),s}}this.defaults={...this.defaults,...r}}),this}setOptions(o){return this.defaults={...this.defaults,...o},this}lexer(o,e){return te.lex(o,e??this.defaults)}parser(o,e){return re.parse(o,e??this.defaults)}parseMarkdown(o){return(e,t)=>{let r={...t},i={...this.defaults,...r},n=this.onError(!!i.silent,!!i.async);if(this.defaults.async===!0&&r.async===!1)return n(new Error("marked(): The async option was set to true by an extension. Remove async: false from the parse options object to return a Promise."));if(typeof e>"u"||e===null)return n(new Error("marked(): input parameter is undefined or null"));if(typeof e!="string")return n(new Error("marked(): input parameter is of type "+Object.prototype.toString.call(e)+", string expected"));if(i.hooks&&(i.hooks.options=i,i.hooks.block=o),i.async)return(async()=>{let a=i.hooks?await i.hooks.preprocess(e):e,s=await(i.hooks?await i.hooks.provideLexer():o?te.lex:te.lexInline)(a,i),l=i.hooks?await i.hooks.processAllTokens(s):s;i.walkTokens&&await Promise.all(this.walkTokens(l,i.walkTokens));let u=await(i.hooks?await i.hooks.provideParser():o?re.parse:re.parseInline)(l,i);return i.hooks?await i.hooks.postprocess(u):u})().catch(n);try{i.hooks&&(e=i.hooks.preprocess(e));let a=(i.hooks?i.hooks.provideLexer():o?te.lex:te.lexInline)(e,i);i.hooks&&(a=i.hooks.processAllTokens(a)),i.walkTokens&&this.walkTokens(a,i.walkTokens);let s=(i.hooks?i.hooks.provideParser():o?re.parse:re.parseInline)(a,i);return i.hooks&&(s=i.hooks.postprocess(s)),s}catch(a){return n(a)}}}onError(o,e){return t=>{if(t.message+=`
marked.`,o){let r="<p>An error occurred:</p><pre>"+ne(t.message+"",!0)+"</pre>";return e?Promise.resolve(r):r}if(e)return Promise.reject(t);throw t}}},Ae=new El;function $(o,e){return Ae.parse(o,e)}$.options=$.setOptions=function(o){return Ae.setOptions(o),$.defaults=Ae.defaults,Ui($.defaults),$};$.getDefaults=yo;$.defaults=Te;$.use=function(...o){return Ae.use(...o),$.defaults=Ae.defaults,Ui($.defaults),$};$.walkTokens=function(o,e){return Ae.walkTokens(o,e)};$.parseInline=Ae.parseInline;$.Parser=re;$.parser=re.parse;$.Renderer=Dt;$.TextRenderer=Co;$.Lexer=te;$.lexer=te.lex;$.Tokenizer=Mt;$.Hooks=Ve;$.parse=$;$.options;$.setOptions;$.use;$.walkTokens;$.parseInline;re.parse;te.lex;const Tt=document.getElementById("update-dialog"),$l=document.getElementById("close-update"),Al=document.querySelector(".changelog"),Ue=document.querySelector(".install"),hr=document.querySelector(".reboot");let ci,en,tn,rn,pr=!1,Kr=!0;function Cl(o,e){return new Promise((t,r)=>{fetch(o).then(i=>{if(!i.ok)throw new Error(`HTTP error! status: ${i.status}`);return i.blob()}).then(i=>{const n=new File([i],e,{type:i.type}),a=new FileReader;a.onload=()=>{const s=a.result.split(",")[1];_(`echo ${s} | base64 -d > ${I}/common/tmp/${e}`).then(({errno:l,stderr:u})=>{l===0?t():r(u)})},a.readAsDataURL(n)}).catch(r)})}async function on(){}function di(){_(`sh ${I}/common/get_extra.sh --release-note ${en}`).then(({stdout:o})=>{window.linkRedirect=Zt,$.setOptions({sanitize:!0,walkTokens(r){if(r.type==="link"){const i=r.href;r.href="javascript:void(0);",r.type="html",r.text=`<a href="javascript:void(0);" onclick="linkRedirect('${i}')">${r.text}</a>`}}});const e=o.split(`
`).filter(r=>r.trim()!=="").join(`
`),t=$.parse(e);Al.innerHTML=t})}function Tl(){it.addEventListener("click",async()=>{const{stdout:o}=await _(`
            [ -f ${I}/common/tmp/module.zip ] || echo "noModule"
            [ -f ${I}/common/tmp/changelog.md ] || echo "noChangelog"
            [ ! -f /data/adb/modules/ommega/update ] || echo "updated"
        `);if(o.trim().includes("updated"))Ue.style.display="none",hr.style.display="flex",Tt.show();else if(o.trim().includes("noChangelog"))y("prompt_downloading"),await Cl(rn,"changelog.md"),di(),Tt.show(),setTimeout(()=>{it.click()},200);else if(o.trim().includes("noModule")){if(pr)return;pr=!0,Y("sh",[`${I}/common/get_extra.sh`,"--get-update",`${tn}`],{env:{PATH:"$PATH:/data/adb/ap/bin:/data/adb/ksu/bin:/data/adb/magisk:/data/data/com.termux/files/usr/bin"}}).on("exit",t=>{pr=!1,t===0?(y("prompt_downloaded"),Ue.style.display="flex"):y("prompt_download_fail",!1)})}else Ue.style.display="flex",di(),Tt.show()}),$l.addEventListener("click",()=>Tt.close()),Ue.addEventListener("click",async()=>{y("prompt_installing");const o=Y("sh",[`${I}/common/get_extra.sh`,"--install-update"],{env:{PATH:"$PATH:/data/adb/ap/bin:/data/adb/ksu/bin:/data/adb/magisk"}});o.stderr.on("data",e=>{console.error("Error during installation:",e)}),o.on("exit",e=>{e===0?(y("prompt_installed"),Ue.style.display="none",hr.style.display="flex"):y("prompt_install_fail",!1)})}),hr.addEventListener("click",async()=>{try{y("prompt_rebooting"),await new Promise(o=>setTimeout(o,1e3)),await _("svc power reboot")}catch(o){y("prompt_reboot_fail",!1),console.error("Fail to reboot:",o)}})}document.body.removeAttribute("unresolved");const an=document.querySelector(".loading"),It=document.getElementById("prompt"),sn=document.querySelector(".floating-btn");let I;const pe=[],me=[],Dl=[];let Xr=!1;window.wx=new vo;async function Nl(){try{const{errno:o}=await _("[ -d /data/adb/modules/.ommega ]");I=o===0?"/data/adb/modules/.ommega":"/data/adb/modules/ommega"}catch(o){console.error("Error getting base path:",o)}}function Fl(){_(`grep '^version=' ${I}/module.prop | cut -d'=' -f2`).then(({stdout:o})=>{document.getElementById("module-version").textContent=o})}async function qt(){Xr=!0,sn.classList.add("hide"),le.value="",se.innerHTML="",an.style.display="flex",document.querySelector(".uninstall-container").style.display="none",window.scrollTo(0,0),Kr===!1&&(on(),_(`rm -f "${I}/common/tmp/exclude-list"`)),Mi(),Xr=!1}function Hl(){const o=document.getElementById("select-denylist");_("command -v magisk").then(({errno:e})=>{e===0&&(o.style.display="flex")})}function Ul(){_("echo $TMPDIR").then(o=>{o.errno===0&&o.stdout.includes("com.sukisu.ultra")&&_("cat /data/data/com.sukisu.ultra/shared_prefs/card_settings.xml").then(e=>{if(e.errno===0)try{const r=new DOMParser().parseFromString(e.stdout,"text/xml"),i=r.querySelector('float[name="card_alpha"]'),n=r.querySelector('float[name="card_dim"]');if(i&&i.getAttribute("value")&&n&&n.getAttribute("value")){const a=parseFloat(i.getAttribute("value")),s=parseFloat(n.getAttribute("value"));if(!isNaN(a)&&!isNaN(s)){const l=Math.round(a*100)/100,u=Math.round(s*100)/100;document.querySelectorAll(".card-alpha").forEach(d=>{let m=window.getComputedStyle(d).backgroundColor||d.style.backgroundColor||"";const v=Vl(m,l,u);v&&(d.style.backgroundColor=v)})}}}catch{}})})}function Vl(o,e,t){if(!o)return null;o=o.trim();let r,i,n;const a=o.match(/rgba?\(([^)]+)\)/i);if(a)[r,i,n]=a[1].split(",").map(g=>parseInt(g.trim())||0);else{const v=o.replace("#",""),g=v.length;if(g===3||g===6||g===8){const b=g===3?v.replace(/./g,"$&$&"):v;r=parseInt(b.slice(0,2),16)||0,i=parseInt(b.slice(2,4),16)||0,n=parseInt(b.slice(4,6),16)||0}else return null}r/=255,i/=255,n/=255;const s=Math.max(r,i,n),l=Math.min(r,i,n);let u,d,p=(s+l)/2;if(s===l)u=d=0;else{const v=s-l;switch(d=p>.5?v/(2-s-l):v/(s+l),s){case r:u=(i-n)/v+(i<n?6:0);break;case i:u=(n-r)/v+2;break;case n:u=(r-i)/v+4;break}u/=6}const m=t/100;return p=p*(1-m),u=Math.round(u*360),d=Math.round(d*100),p=Math.round(p*100),`hsla(${u}, ${d}%, ${p}%, ${e})`}function y(o,e=!0,t=3e3){It.textContent=Ee[o],It.classList.toggle("error",!e),It.classList.add("show");const r=document.querySelector(".prompt-container");try{r&&!r.matches(":popover-open")&&r.showPopover()}catch{}window.promptTimeout&&clearTimeout(window.promptTimeout),window.promptTimeout=setTimeout(()=>{It.classList.remove("show");try{r&&r.matches(":popover-open")&&r.hidePopover()}catch{}},t)}function Zt(o){Me("Redirecting to "+o),setTimeout(()=>{_(`am start -a android.intent.action.VIEW -d ${o}`).then(({errno:e})=>{e!==0&&Me("Failed to open link")})},100)}document.getElementById("save").onclick=()=>{const o=Array.from(se.querySelectorAll("md-checkbox")).filter(i=>i.checked).map(i=>i.closest(".card").getAttribute("data-package"));let e=new Set(o);Dl.forEach(i=>{e.add(i)}),e=Array.from(e);const r=e.map(i=>pe.includes(i)?`${i}!`:me.includes(i)?`${i}?`:i).join(`
`);_(`echo "${r}" | sort -u > /data/adb/ommega/ommegadata/target.txt`).then(({errno:i})=>{if(i===0){for(const n of pe)_(`sed -i 's/^${n}$/${n}!/' /data/adb/ommega/ommegadata/target.txt`);for(const n of me)_(`sed -i 's/^${n}$/${n}?/' /data/adb/ommega/ommegadata/target.txt`);y("prompt_saved_target"),qt()}else y("prompt_save_error",!1)})};document.querySelector(".uninstall-container").onclick=()=>{const o=document.getElementById("uninstall-confirmation-dialog");o.show(),document.getElementById("cancel-uninstall").onclick=()=>{o.close()},document.getElementById("confirm-uninstall").onclick=()=>{_(`sh ${I}/common/get_extra.sh --uninstall`).then(({errno:e})=>{e===0?y("prompt_uninstall_prompt"):y("prompt_uninstall_failed",!1)}),o.close()}};function Wl(){window.$ommega&&Object.keys($ommega).length>0&&$ommega.setLightStatusBars(!window.matchMedia("(prefers-color-scheme: dark)").matches)}function jl(){const o=r=>{document.documentElement.classList.toggle("dialog-open",r),document.body.style.overflow=r?"hidden":"",document.documentElement.style.touchAction=r?"none":""},e=r=>{o(!!r.open),new MutationObserver(n=>{for(const a of n)a.type==="attributes"&&a.attributeName==="open"&&o(!!r.open)}).observe(r,{attributes:!0,attributeFilter:["open"]})};document.querySelectorAll("md-dialog").forEach(e),new MutationObserver(r=>{for(const i of r){for(const n of i.addedNodes){if(n.nodeType!==Node.ELEMENT_NODE)continue;const a=n;a.tagName&&a.tagName.toLowerCase()==="md-dialog"?e(a):a.querySelectorAll&&a.querySelectorAll("md-dialog").forEach(e)}i.removedNodes&&i.removedNodes.length&&(document.querySelectorAll("md-dialog[open]").length>0||o(!1))}}).observe(document.body,{childList:!0,subtree:!0})}let hi=window.scrollY;window.addEventListener("scroll",()=>{if(document.querySelectorAll("md-menu").forEach(e=>e.close()),Xr)return;const o=window.scrollY>hi&&window.scrollY>40;sn.classList.toggle("hide",o),document.querySelectorAll(".header-bg").forEach(e=>{e.classList.toggle("scroll",window.scrollY>10)}),hi=window.scrollY});wx.on(window,"back",()=>{for(const o of document.querySelectorAll("md-dialog"))if(o.open){o.close();return}webui.exit()});document.querySelectorAll("md-dialog").forEach(o=>{const e=o.getOpenAnimation,t=o.getCloseAnimation;o.getOpenAnimation=()=>{const r=e.call(o),i={};return Object.keys(r).forEach(n=>i[n]=r[n]),i.dialog=[[[{opacity:0,transform:"translateY(50px)"},{opacity:1,transform:"translateY(0)"}],{duration:300,easing:"ease"}]],i.scrim=[[[{opacity:0},{opacity:.32}],{duration:300,easing:"linear"}]],i.container=[],i},o.getCloseAnimation=()=>{const r=t.call(o),i={};return Object.keys(r).forEach(n=>i[n]=r[n]),i.dialog=[[[{opacity:1,transform:"translateY(0)"},{opacity:0,transform:"translateY(-50px)"}],{duration:300,easing:"ease"}]],i.scrim=[[[{opacity:.32},{opacity:0}],{duration:300,easing:"linear"}]],i.container=[],i}});document.addEventListener("DOMContentLoaded",async()=>{await Os(),await Nl(),Wl(),Fl(),Ms(),Mi(),Hl(),jl(),document.getElementById("refresh").onclick=qt});const Qt=document.getElementById("about-dialog"),Kl=document.getElementById("close-about");let oe=!1;document.getElementById("about").addEventListener("click",()=>{Qt.show()});Kl.onclick=()=>Qt.close();function Yl(o){y("prompt_downloading",!0,2e4),Y("sh",[`${I}/common/get_extra.sh`,"--get-update",`${o}`],{env:{PATH:"$PATH:/data/adb/ap/bin:/data/adb/ksu/bin:/data/adb/magisk:/data/data/com.termux/files/usr/bin"}}).on("exit",t=>{t===0?Gl():(y("prompt_download_fail",!1),oe=!1)})}function Gl(){y("prompt_installing");const o=Y("sh",[`${I}/common/get_extra.sh`,"--install-update"],{env:{PATH:"$PATH:/data/adb/ap/bin:/data/adb/ksu/bin:/data/adb/magisk"}});o.stderr.on("data",e=>{console.error("Error during installation:",e)}),o.on("exit",e=>{e===0?y("prompt_installed"):y("prompt_install_fail",!1),oe=!1})}const To=document.getElementById("boot-hash-dialog"),Ht=document.getElementById("boot-hash-input"),ln=document.getElementById("boot-hash-save-button"),Xl=document.getElementById("cancel-boot-hash");window.trimInput=o=>{o.value=o.value.replace(/\s+/g,"").toLowerCase()};document.getElementById("boot-hash").addEventListener("click",async()=>{To.show(),_(`grep '^resetprop ro.boot.vbmeta.digest' /data/adb/ommega/ommegadata/webui-props.sh 2>/dev/null | tail -1 | sed 's/.*resetprop ro.boot.vbmeta.digest //; s/"$//'`).then(({errno:o,stdout:e})=>{if(o!==0||!e.trim())Ht.value="";else{const t=e.trim().replace(/\"/g,"");Ht.value=t||""}})});ln.addEventListener("click",async()=>{const o=Ht.value.trim(),POST_FS_DATA=`/data/adb/ommega/ommegadata/webui-props.sh`;if(o!==""&&!/^[0-9a-f]{64}$/.test(o)){y("trust_value_invalid",!1);return}if(o===""){_(`mkdir -p /data/adb/ommega/ommegadata; touch "${POST_FS_DATA}"; sed -i '/^resetprop ro.boot.vbmeta.digest/d' "${POST_FS_DATA}"`).then(({errno:e,stderr:u})=>{e!==0&&console.error("boot-hash clear stderr:",u);y("prompt_boot_hash_cleared"),To.close()})}else{_(`mkdir -p /data/adb/ommega/ommegadata; touch "${POST_FS_DATA}"; sed -i '/^resetprop ro.boot.vbmeta.digest/d' "${POST_FS_DATA}"; echo 'resetprop ro.boot.vbmeta.digest ${o}' >> "${POST_FS_DATA}"`).then(({errno:e,stderr:u})=>{e!==0&&console.error("boot-hash set stderr:",u);y("prompt_boot_hash_set"),To.close()})}});Xl.addEventListener("click",()=>{To.close()});Ht.addEventListener("keydown",o=>{o.key==="Enter"&&ln.click()});const BkDlg=document.getElementById("boot-key-dialog"),BkInp=document.getElementById("boot-key-input"),BkSave=document.getElementById("boot-key-save-button"),BkCancel=document.getElementById("cancel-boot-key");window.trimInput=o=>{o.value=o.value.replace(/\s+/g,"").toLowerCase()};document.getElementById("boot-key").addEventListener("click",async()=>{BkDlg.show(),_(`grep '^resetprop ro.boot.vbmeta.public_key_digest' /data/adb/ommega/ommegadata/webui-props.sh 2>/dev/null | tail -1 | sed 's/.*resetprop ro.boot.vbmeta.public_key_digest //; s/"$//'`).then(({errno:o,stdout:e})=>{if(o!==0||!e.trim())BkInp.value="";else{const t=e.trim().replace(/\"/g,"");BkInp.value=t||""}})});BkSave.addEventListener("click",async()=>{const o=BkInp.value.trim(),POST_FS_DATA=`/data/adb/ommega/ommegadata/webui-props.sh`;if(o!==""&&!/^[0-9a-f]{64}$/.test(o)){y("trust_value_invalid",!1);return}if(o===""){_(`mkdir -p /data/adb/ommega/ommegadata; touch "${POST_FS_DATA}"; sed -i '/^resetprop ro.boot.vbmeta.public_key_digest/d' "${POST_FS_DATA}"`).then(({errno:e,stderr:u})=>{e!==0&&console.error("boot-key clear stderr:",u);y("prompt_boot_key_cleared"),BkDlg.close()})}else{_(`mkdir -p /data/adb/ommega/ommegadata; touch "${POST_FS_DATA}"; sed -i '/^resetprop ro.boot.vbmeta.public_key_digest/d' "${POST_FS_DATA}"; echo 'resetprop ro.boot.vbmeta.public_key_digest ${o}' >> "${POST_FS_DATA}"`).then(({errno:e,stderr:u})=>{e!==0&&console.error("boot-key set stderr:",u);y("prompt_boot_key_set"),BkDlg.close()})}});BkCancel.addEventListener("click",()=>{BkDlg.close()});BkInp.addEventListener("keydown",o=>{o.key==="Enter"&&BkSave.click()});const RemoteConfigDialog=document.getElementById("remote-config-dialog"),RemoteConfigUrl=document.getElementById("remote-config-url"),RemoteConfigDeviceId=document.getElementById("remote-config-device-id"),RemoteConfigToken=document.getElementById("remote-config-token"),RemoteConfigRemote=document.getElementById("remote-config-remote"),RemoteConfigTlsInsecure=document.getElementById("remote-config-tls-insecure"),RemoteConfigTlsPin=document.getElementById("remote-config-tls-pin"),RemoteConfigCancel=document.getElementById("cancel-remote-config"),RemoteConfigSave=document.getElementById("save-remote-config");const CONFIG_PATH="/data/adb/ommega/ommegadata/config";async function loadRemoteConfig(){try{const{errno:err,stdout:content}=await _(`cat ${CONFIG_PATH} 2>/dev/null`);if(err!==0){RemoteConfigUrl.value="";RemoteConfigDeviceId.value="";RemoteConfigToken.value="";RemoteConfigRemote.checked=false;RemoteConfigTlsInsecure.checked=false;RemoteConfigTlsPin.value="";RemoteConfigDebugLogging.checked=false;return}RemoteConfigTlsPin.value="";const lines=content.split("\n");for(const line of lines){if(line.startsWith("url:"))RemoteConfigUrl.value=line.substring(4).trim();else if(line.startsWith("device_id:"))RemoteConfigDeviceId.value=line.substring(10).trim();else if(line.startsWith("token:"))RemoteConfigToken.value=line.substring(6).trim();else if(line.startsWith("remote:"))RemoteConfigRemote.checked=line.substring(7).trim().toLowerCase()==="true"||line.substring(7).trim()==="1";else if(line.startsWith("tls_pin_sha256:"))RemoteConfigTlsPin.value=line.substring(line.indexOf(":")+1).trim();else if(line.startsWith("tls_insecure:"))RemoteConfigTlsInsecure.checked=line.substring(line.indexOf(":")+1).trim().toLowerCase()==="true"||line.substring(line.indexOf(":")+1).trim()==="1";else if(line.startsWith("debug_logging:")||line.startsWith("debug:")||line.startsWith("verbose:"))RemoteConfigDebugLogging.checked=line.substring(line.indexOf(":")+1).trim().toLowerCase()==="true"||line.substring(line.indexOf(":")+1).trim()==="1"}}catch(err){console.error("Failed to load remote config:",err)}}document.getElementById("remote-config").addEventListener("click",async()=>{RemoteConfigDialog.show(),await loadRemoteConfig()});RemoteConfigCancel.addEventListener("click",()=>{RemoteConfigDialog.close()});RemoteConfigSave.addEventListener("click",async()=>{const url=RemoteConfigUrl.value.trim(),deviceId=RemoteConfigDeviceId.value.trim(),token=RemoteConfigToken.value.trim(),remote=RemoteConfigRemote.checked,tlsInsecure=RemoteConfigTlsInsecure.checked,tlsPin=RemoteConfigTlsPin.value.replace(/\s+/g,"");if(tlsPin&&!ommegaTlsPinsValid(tlsPin)){y("remote_config_tls_pin_invalid",!1);return}let config="";url&&(config+=`url: ${url}\n`);deviceId&&(config+=`device_id: ${deviceId}\n`);token&&(config+=`token: ${token}\n`);config+=`remote: ${remote}\n`;config+=`tls_insecure: ${tlsInsecure}\n`;tlsPin&&(config+=`tls_pin_sha256: ${tlsPin}\n`);_(`mkdir -p /data/adb/ommega && echo "${config.trim()}" > ${CONFIG_PATH} && chmod 644 ${CONFIG_PATH}`).then(({errno:err})=>{err===0?(y("remote_config_save_success"),RemoteConfigDialog.close()):y("remote_config_save_failed",!1)})});

const AutomationDialog = document.getElementById('automation-settings-dialog');
const AutomationMenu = document.getElementById('automation-settings');
const CloseAutomation = document.getElementById('close-automation-settings');
const KeyboxAutoToggle = document.getElementById('keybox-auto-toggle');
const KeyboxAutoSourceGrid = document.getElementById('keybox-auto-source-grid');
const KeyboxIntervalGrid = document.getElementById('keybox-interval-grid');
const CurrentInterval = document.getElementById('current-interval');
const IntervalCustomInput = document.getElementById('interval-custom-input');
const IntervalUnitToggle = document.getElementById('interval-unit-toggle');
const IntervalCustomSet = document.getElementById('interval-custom-set');
const FetchKeyboxNow = document.getElementById('fetch-keybox-now');

const AUTO_CONFIG_PATH = '/data/adb/ommega/ommegadata/auto_config';

async function loadAutoConfig() {
  try {
    const {errno: err, stdout: content} = await _(`cat ${AUTO_CONFIG_PATH} 2>/dev/null`);
    if (err !== 0) {
      setDefaultConfig();
      return;
    }
    const config = JSON.parse(content);
    KeyboxAutoToggle.querySelector('.toggle-track').classList.toggle('active', config.keyboxAuto || false);
    
    const activeSource = KeyboxAutoSourceGrid.querySelector(`.source-card[data-value="${config.keyboxSource || 'yurikey'}"]`);
    if (activeSource) {
      KeyboxAutoSourceGrid.querySelectorAll('.source-card').forEach(card => card.classList.remove('active'));
      activeSource.classList.add('active');
    }
    
    updateIntervalDisplay(config.keyboxInterval || 86400);
    const activeInterval = KeyboxIntervalGrid.querySelector(`.interval-chip[data-seconds="${config.keyboxInterval || 86400}"]`);
    if (activeInterval) {
      KeyboxIntervalGrid.querySelectorAll('.interval-chip').forEach(chip => chip.classList.remove('active'));
      activeInterval.classList.add('active');
    }
  } catch {
    setDefaultConfig();
  }
}

function setDefaultConfig() {
  KeyboxAutoToggle.querySelector('.toggle-track').classList.remove('active');
  KeyboxAutoSourceGrid.querySelectorAll('.source-card').forEach(card => card.classList.remove('active'));
  const defaultSource = KeyboxAutoSourceGrid.querySelector('.source-card[data-value="yurikey"]');
  if (defaultSource) defaultSource.classList.add('active');
  updateIntervalDisplay(86400);
}

async function saveAutoConfig(config) {
  const existingConfig = await getCurrentConfig();
  const newConfig = {keyboxAuto: existingConfig.keyboxAuto || false,
    keyboxSource: existingConfig.keyboxSource || "yurikey",
    keyboxInterval: existingConfig.keyboxInterval || 86400, ...config};
  const configJson = JSON.stringify(newConfig);
  const tmpFile = `/tmp/auto_config_${Math.random().toString(36).substr(2, 9)}`;
  await _(`echo "${configJson.replace(/"/g, '\\"')}" > "${tmpFile}" && mkdir -p /data/adb/ommega && cat "${tmpFile}" > /data/adb/ommega/ommegadata/auto_config && rm -f "${tmpFile}" && chmod 644 /data/adb/ommega/ommegadata/auto_config`);
}

async function getCurrentConfig() {
  try {
    const {errno: err, stdout: content} = await _(`cat /data/adb/ommega/ommegadata/auto_config 2>/dev/null`);
    if (err !== 0) return {};
    return JSON.parse(content);
  } catch {
    return {};
  }
}

function updateIntervalDisplay(seconds) {
  let display;
  if (seconds < 3600) {
    display = `${Math.floor(seconds / 60)} min`;
  } else if (seconds < 86400) {
    display = `${Math.floor(seconds / 3600)} hr`;
  } else {
    display = `${Math.floor(seconds / 86400)} day`;
  }
  CurrentInterval.textContent = display;
}

AutomationMenu.addEventListener('click', async () => {
  await loadAutoConfig();
  AutomationDialog.show();
});

CloseAutomation.addEventListener('click', () => {
  AutomationDialog.close();
});

KeyboxAutoToggle.addEventListener('click', async () => {
  const track = KeyboxAutoToggle.querySelector('.toggle-track');
  const isActive = track.classList.toggle('active');
  await saveAutoConfig({keyboxAuto: isActive});
  if (isActive) {
    y('prompt_keybox_auto_enabled');
  }
});

KeyboxAutoSourceGrid.addEventListener('click', async (e) => {
  const card = e.target.closest('.source-card');
  if (!card || card.hasAttribute('data-action')) return;
  
  KeyboxAutoSourceGrid.querySelectorAll('.source-card').forEach(c => c.classList.remove('active'));
  card.classList.add('active');
  
  const source = card.getAttribute('data-value');
  await saveAutoConfig({keyboxSource: source});
  y('prompt_source_selected');
});

KeyboxIntervalGrid.addEventListener('click', async (e) => {
  const chip = e.target.closest('.interval-chip');
  if (!chip) return;
  
  KeyboxIntervalGrid.querySelectorAll('.interval-chip').forEach(c => c.classList.remove('active'));
  chip.classList.add('active');
  
  const seconds = parseInt(chip.getAttribute('data-seconds'));
  updateIntervalDisplay(seconds);
  await saveAutoConfig({keyboxInterval: seconds});
  y('prompt_interval_set');
});

IntervalUnitToggle.addEventListener('click', (e) => {
  const btn = e.target.closest('.unit-btn');
  if (!btn) return;
  
  IntervalUnitToggle.querySelectorAll('.unit-btn').forEach(b => b.classList.remove('selected'));
  btn.classList.add('selected');
});

IntervalCustomSet.addEventListener('click', async () => {
  const value = parseInt(IntervalCustomInput.value);
  if (isNaN(value) || value <= 0) {
    y('prompt_invalid_interval', false);
    return;
  }
  
  const unitBtn = IntervalUnitToggle.querySelector('.unit-btn.selected');
  const multiplier = parseInt(unitBtn.getAttribute('data-mult'));
  const seconds = value * multiplier;
  
  KeyboxIntervalGrid.querySelectorAll('.interval-chip').forEach(c => c.classList.remove('active'));
  updateIntervalDisplay(seconds);
  await saveAutoConfig({keyboxInterval: seconds});
  IntervalCustomInput.value = '';
  y('prompt_interval_set');
});

FetchKeyboxNow.addEventListener('click', async () => {
  y('prompt_fetching_key', true, 10000);
  const config = await getCurrentConfig();
  const source = config.keyboxSource || 'yurikey';
  
  try {
    if (source === 'yurikey') {
      await Ns('https://raw.githubusercontent.com/Yurii0307/yurikey/main/key', 'https://hub.gitmirror.com/raw.githubusercontent.com/Yurii0307/yurikey/main/key');
    } else if (source === 'upstream') {
      await Ns('https://raw.githubusercontent.com/KOWX712/Tricky-Addon-Update-Target-List/keybox/.extra', 'https://hub.gitmirror.com/raw.githubusercontent.com/KOWX712/Tricky-Addon-Update-Target-List/keybox/.extra', true);
    } else if (source === 'aosp') {
      await Ds();
    } else if (source === 'unknown') {
      const xml = `<?xml version="1.0" encoding="UTF-8"?>
<AndroidAttestation>
    <NumberOfKeyboxes>1</NumberOfKeyboxes>
    <Keybox DeviceID="ANDROID-5815A10A">
        <Key algorithm="ecdsa">
            <PrivateKey format="pem">
-----BEGIN EC PRIVATE KEY-----
MHcCAQEEIIQJEOKkrRLyMajmwO7N8DNlbfjx5cabOCjdYTmhR1Z1oAoGCCqGSM49
AwEHoUQDQgAEzyZRoW3JBDZiEQTPq5Sh3jtWMZrsLh86VjGFy8N3ygZQhQLw1Gcn
rg3Dw6v3SxVzG5WJeCLJr3MjqyGjfw4yBg==
-----END EC PRIVATE KEY-----
            </PrivateKey>
            <CertificateChain>
                <NumberOfCertificates>2</NumberOfCertificates>
                <Certificate format="pem">
-----BEGIN CERTIFICATE-----
MIIBojCCAUigAwIBAgIUJd50Q3FxShl1I8SJHBsGVDweBNAwCgYIKoZIzj0EAwIw
OTELMAkGA1UEBhMCVVMxEDAOBgNVBAoMB0FuZHJvaWQxGDAWBgNVBAMMD0FuZHJv
aWQgUm9vdCBDQTAeFw0yNjA1MTIwODE3MDVaFw00OTAxMDEwMDAwMDBaMEExCzAJ
BgNVBAYTAlVTMRAwDgYDVQQKDAdBbmRyb2lkMSAwHgYDVQQDDBdBbmRyb2lkIElu
dGVybWVkaWF0ZSBDQTBZMBMGByqGSM49AgEGCCqGSM49AwEHA0IABM8mUaFtyQQ2
YhEEz6uUod47VjGa7C4fOlYxhcvDd8oGUIUC8NRnJ64Nw8Or90sVcxuViXgiya9z
I6sho38OMgajJjAkMA4GA1UdDwEB/wQEAwIBhjASBgNVHRMBAf8ECDAGAQH/AgEA
MAoGCCqGSM49BAMCA0gAMEUCIGNSwWGAb7QBanInotkgU3t1HCj7BNdH0iMHX7Il
GO9gAiEAv5aij8IUZH5VjA+K4fSa14vyS4Pn6nFGfW5m4Zsz09E=
-----END CERTIFICATE-----
                </Certificate>
                <Certificate format="pem">
-----BEGIN CERTIFICATE-----
MIIBmTCCAT+gAwIBAgIUFb7CabffckZRGpwna6oBJuUOdL0wCgYIKoZIzj0EAwIw
OTELMAkGA1UEBhMCVVMxEDAOBgNVBAoMB0FuZHJvaWQxGDAWBgNVBAMMD0FuZHJv
aWQgUm9vdCBDQTAgFw0yNjA1MTIwODE3MDVaGA8yMDUwMDEwMTAwMDAwMFowOTEL
MAkGA1UEBhMCVVMxEDAOBgNVBAoMB0FuZHJvaWQxGDAWBgNVBAMMD0FuZHJvaWQg
Um9vdCBDQTBZMBMGByqGSM49AgEGCCqGSM49AwEHA0IABAjzW2mQ0BQxive39dc5
GXR4CDLLpme5g8s0oL+bilKEUGYdZNehAa35f39BbAAt796IRP5QNnMu4drVhZ/w
OsijIzAhMA4GA1UdDwEB/wQEAwIBhjAPBgNVHRMBAf8EBTADAQH/MAoGCCqGSM49
BAMCA0gAMEUCICNgyusHCjy56Rf8B85jlyReQVIlYyb8bNLyVF+lXLcNAiEA6nfw
xl/U8d9QbA6GBEIQ3sabvcKgdjRmVFh0S6wq7jM=
-----END CERTIFICATE-----
                </Certificate>
            </CertificateChain>
        </Key>
    </Keybox>
</AndroidAttestation>`;
      await go(xml);
      y('prompt_unknown_key_set');
    }
  } catch {
    y('prompt_no_internet', false);
  }
});

const OMMEGA_TARGET = "/data/adb/ommega/ommegadata/target.txt";
const OMMEGA_SYSTEM_APP = "/data/adb/ommega/ommegadata/system_app";
const OMMEGA_APP_CHUNK = 24;

function ommegaEsc(s) {
  return String(s ?? "").replace(/[&<>"']/g, c => ({
    "&": "&amp;",
    "<": "&lt;",
    ">": "&gt;",
    '"': "&quot;",
    "'": "&#39;"
  }[c]));
}

function ommegaShellQuote(s) {
  return "'" + String(s ?? "").replace(/'/g, "'\\''") + "'";
}

async function ommegaNames(pkgs, applist) {
  const out = new Map();
  for (const pkg of pkgs) {
    const cached = applist[pkg];
    out.set(pkg, cached && String(cached).trim() ? String(cached).trim() : pkg);
  }
  if (typeof globalThis.ksu?.getPackagesInfo === "function" && pkgs.length) {
    const chunk = 80;
    for (let i = 0; i < pkgs.length; i += chunk) {
      try {
        const infos = JSON.parse(ksu.getPackagesInfo(JSON.stringify(pkgs.slice(i, i + chunk))));
        for (const info of infos || []) {
          const pkg = info.packageName || info.package;
          const name = info.appLabel || info.appName || info.label;
          if (pkg && name && String(name).trim()) out.set(pkg, String(name).trim());
        }
      } catch {}
    }
  } else if (typeof $packageManager !== "undefined") {
    for (const pkg of pkgs) {
      try {
        const label = $packageManager.getApplicationInfo(pkg, 0, 0).getLabel();
        if (label && String(label).trim()) out.set(pkg, String(label).trim());
      } catch {}
    }
  }
  return pkgs.map(pkg => ({appName: out.get(pkg) || pkg, packageName: pkg}));
}

Mi = async function () {
  await _("cat " + OMMEGA_TARGET).then(({errno: a, stdout: s}) => {
    a === 0 ? Qe = Jo(s) : typeof ksu > "u" ? Qe = Jo("com.example.one\ncom.example.two!\ncom.example.three?") : Me("Failed to read target.txt!");
  });
  let applist = {};
  try {
    applist = (await (await fetch("applist.json")).json()).reduce((acc, item) => {
      acc[item.package_name] = item.app_name;
      return acc;
    }, {});
  } catch (err) {
    console.warn("Failed to fetch applist.json:", err);
  }
  const sysFile = await _('cat "' + OMMEGA_SYSTEM_APP + '" || true');
  const user = await Zo("user").catch(() => []);
  const extra = sysFile.stdout.split("\n").map(line => line.trim()).filter(line => line && !line.startsWith("#"));
  const pkgs = Array.from(new Set([...user, ...Qe, ...extra].filter(Boolean)));
  $s(await ommegaNames(pkgs, applist));
};

$s = function (apps) {
  const sorted = apps.sort((a, b) => {
    const aSel = Qe.includes(a.packageName);
    const bSel = Qe.includes(b.packageName);
    return aSel !== bSel ? (aSel ? -1 : 1) : (a.appName || "").localeCompare(b.appName || "");
  });
  se.innerHTML = "";
  an.style.display = "none";
  document.querySelector(".floating-btn").classList.remove("hide");
  if (it) se.appendChild(it);
  const showIcon = typeof $packageManager !== "undefined" || typeof globalThis.ksu?.listPackages === "function";
  const render = start => {
    if (start >= sorted.length) {
      document.querySelector(".uninstall-container").style.display = "none";
      Is();
      Ss();
      Di();
      Ul();
      if (showIcon) As();
      return;
    }
    const frag = document.createDocumentFragment();
    // Search filters the live DOM; rendering only part of the list makes
    // apps below the last chunk unfindable until their frame arrives. Build
    // the complete card list in this frame so every installed app is
    // searchable immediately.
    const end = sorted.length;
    for (let i = start; i < end; i++) {
      const {appName, packageName} = sorted[i];
      const node = document.importNode(Es, true);
      node.querySelector(".content").setAttribute("data-package", packageName);
      const nameEl = node.querySelector(".name");
      nameEl.setAttribute("for", "checkbox-" + packageName);
      nameEl.innerHTML = `
            <div class="app-icon-container" style="display:${showIcon ? "flex" : "none"};">
                <div class="loader" data-package="${ommegaEsc(packageName)}"></div>
                <img class="app-icon" data-package="${ommegaEsc(packageName)}" />
            </div>
            <div class="app-info">
                <div class="app-name">${ommegaEsc(appName)}</div>
                <div class="package-name">${ommegaEsc(packageName)}</div>
            </div>
        `;
      const box = node.querySelector("md-checkbox");
      box.id = "checkbox-" + packageName;
      if (Qe.includes(packageName)) {
        box.checked = true;
        node.querySelector(".card").classList.add("selected");
      }
      frag.appendChild(node);
    }
    se.appendChild(frag);
    requestAnimationFrame(() => render(end));
  };
  requestAnimationFrame(() => render(0));
};

qi = function (checked) {
  const boxes = se.querySelectorAll("md-checkbox");
  let i = 0;
  const step = () => {
    const end = Math.min(i + 40, boxes.length);
    for (; i < end; i++) {
      const box = boxes[i];
      const card = box.closest(".card");
      if (card && card.style.display !== "none") {
        box.checked = checked;
        card.classList.toggle("selected", checked);
      }
    }
    if (i < boxes.length) requestAnimationFrame(step);
  };
  requestAnimationFrame(step);
};

document.getElementById("save").onclick = () => {
  const selected = Array.from(se.querySelectorAll("md-checkbox"))
    .filter(box => box.checked)
    .map(box => box.closest(".card").getAttribute("data-package"));
  const pkgs = new Set(selected);
  Dl.forEach(pkg => pkgs.add(pkg));
  const lines = Array.from(pkgs).filter(Boolean).map(pkg =>
    pe.includes(pkg) ? pkg + "!" : me.includes(pkg) ? pkg + "?" : pkg
  ).sort();
  const body = lines.join("\n");
  _(`cat > ${OMMEGA_TARGET} << 'OMMEGA_TARGET_EOF'\n${body}\nOMMEGA_TARGET_EOF`).then(({errno: err}) => {
    if (err === 0) {
      y("prompt_saved_target");
      qt();
    } else {
      y("prompt_save_error", false);
    }
  });
};

document.getElementById("deselect-unnecessary").onclick = async () => {
  try {
    const json = await (await fetch("more-exclude.json")).json();
    const skip = new Set((json.data || []).flatMap(group => group.apps || []).map(app => app["package-name"]).filter(Boolean));
    se.querySelectorAll(".card").forEach(card => {
      const pkg = card.getAttribute("data-package");
      if (!skip.has(pkg)) return;
      const box = card.querySelector("md-checkbox");
      if (!box) return;
      box.checked = false;
      card.classList.remove("selected");
    });
  } catch (err) {
    Me("Failed to get unnecessary apps!");
    console.error("Failed to get unnecessary apps:", err);
  }
};

function ommegaTrustSh() {
  return `${I || "/data/adb/modules/ommega"}/webui-trust.sh`;
}

async function ommegaTrust(...args) {
  const cmd = args.map(a => `'${String(a).replace(/'/g, "")}'`).join(" ");
  return _(`sh "${ommegaTrustSh()}" ${cmd}`);
}

function ommegaRebind(id, handler) {
  const el = document.getElementById(id);
  if (!el || !el.parentNode) return;
  const neu = el.cloneNode(true);
  el.parentNode.replaceChild(neu, el);
  neu.addEventListener("click", handler);
}

const uninstallBtn = document.querySelector(".uninstall-container");
if (uninstallBtn) {
  uninstallBtn.style.display = "none";
  uninstallBtn.onclick = null;
}
["update-dialog", "update-card"].forEach(id => {
  const el = document.getElementById(id);
  if (el) el.style.display = "none";
});

ommegaRebind("boot-hash-save-button", async () => {
  const value = document.getElementById("boot-hash-input").value.trim();
  const dialog = document.getElementById("boot-hash-dialog");
  if (value !== "" && !/^[0-9a-f]{64}$/.test(value)) {
    y("trust_value_invalid", false);
    return;
  }
  const {errno} = await ommegaTrust("hash", value === "" ? "clear" : value);
  if (errno === 0) {
    y(value === "" ? "prompt_boot_hash_cleared" : "prompt_boot_hash_set");
    dialog.close();
  } else {
    y("trust_save_failed", false);
  }
});

ommegaRebind("boot-key-save-button", async () => {
  const value = document.getElementById("boot-key-input").value.trim();
  const dialog = document.getElementById("boot-key-dialog");
  if (value !== "" && !/^[0-9a-f]{64}$/.test(value)) {
    y("trust_value_invalid", false);
    return;
  }
  const {errno} = await ommegaTrust("key", value === "" ? "clear" : value);
  if (errno === 0) {
    y(value === "" ? "prompt_boot_key_cleared" : "prompt_boot_key_set");
    dialog.close();
  } else {
    y("trust_save_failed", false);
  }
});

document.addEventListener("DOMContentLoaded", () => {
  const path = `${I || "/data/adb/modules/ommega"}/module.prop`;
  _(`grep '^version=' "${path}" | cut -d'=' -f2`).then(({stdout}) => {
    const el = document.getElementById("module-version");
    if (el && stdout.trim()) el.textContent = stdout.trim();
  });
});

// Ommega 1.4 target security policy. target.txt contains package names only;
// explicit per-package security levels live in target-security.toml.
const OMMEGA_TARGET_SECURITY = "/data/adb/ommega/ommegadata/target-security.toml";
let ommegaTargetModes = new Map();

function ommegaParseTargetSecurity(contents) {
  const modes = new Map();
  for (const line of String(contents || "").split("\n")) {
    const match = line.match(/^\s*"([^"\\]+)"\s*=\s*"(strongbox|tee)"\s*$/);
    if (match) modes.set(match[1], match[2]);
  }
  return modes;
}

function ommegaTargetSecurityToml(selected) {
  const lines = ["version = 1", "", "[packages]"];
  for (const pkg of [...selected].sort()) {
    const mode = ommegaTargetModes.get(pkg);
    if (mode === "strongbox" || mode === "tee") {
      lines.push(`"${pkg}" = "${mode}"`);
    }
  }
  return lines.join("\n") + "\n";
}

// Mirrors the A client's tls_pin_sha256 parser so a pin the relay would reject
// is never saved: comma-separated SHA-256 hex (colons allowed) or base64.
function ommegaTlsPinsValid(raw) {
  const entries = raw.split(",").map(entry => entry.trim()).filter(Boolean);
  return entries.length > 0 && entries.every(entry => {
    const value = entry.replace(/^sha256\/\/?/, "");
    return /^[0-9A-Fa-f]{64}$/.test(value.replace(/:/g, "")) || /^[A-Za-z0-9+\/]{42}[AEIMQUYcgkosw048]=$/.test(value);
  });
}

function ommegaUtf8Base64(value) {
  const bytes = new TextEncoder().encode(value);
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary);
}

const ommegaBaseAppLoad = Mi;
Mi = async function () {
  const {stdout} = await _(`cat "${OMMEGA_TARGET_SECURITY}" 2>/dev/null || true`);
  ommegaTargetModes = ommegaParseTargetSecurity(stdout);
  return ommegaBaseAppLoad();
};

// Legacy suffixes are accepted once as plain package names, then disappear on save.
Jo = function (contents) {
  return String(contents || "")
    .split("\n")
    .map(line => line.trim().replace(/[!?]+$/, ""))
    .filter(line => line && !line.startsWith("#") && !line.startsWith("["));
};

Ss = function () {
  const dialog = document.getElementById("mode-dialog");
  const appName = document.getElementById("mode-dialog-appname");
  let timer;
  let selectedCard = null;

  const open = card => {
    selectedCard = card;
    const pkg = card.getAttribute("data-package");
    const label = card.querySelector(".app-name")?.textContent || pkg;
    appName.innerHTML = `${ommegaEsc(label)}<br>${ommegaEsc(pkg)}`;
    const mode = ommegaTargetModes.get(pkg) || "global_default";
    document.getElementById("mode-default").checked = mode === "global_default";
    document.getElementById("mode-generate").checked = mode === "strongbox";
    document.getElementById("mode-hack").checked = mode === "tee";
    dialog.show();
  };

  const choose = mode => {
    if (!selectedCard || !mode) {
      dialog.close();
      selectedCard = null;
      return;
    }
    const pkg = selectedCard.getAttribute("data-package");
    if (mode === "global_default") ommegaTargetModes.delete(pkg);
    else ommegaTargetModes.set(pkg, mode);
    Di();
    selectedCard = null;
    setTimeout(() => dialog.close(), 200);
  };

  document.getElementById("mode-default").onclick = () => choose("global_default");
  document.getElementById("mode-generate").onclick = () => choose("strongbox");
  document.getElementById("mode-hack").onclick = () => choose("tee");
  document.getElementById("mode-cancel").onclick = () => choose();
  se.querySelectorAll(".card").forEach(card => {
    card.addEventListener("pointerdown", () => {
      if (card.querySelector("md-checkbox")?.checked) timer = setTimeout(() => open(card), 500);
    });
    card.addEventListener("pointerup", () => clearTimeout(timer));
    card.addEventListener("pointercancel", () => clearTimeout(timer));
  });
};

Di = function () {
  se.querySelectorAll(".card").forEach(card => {
    const pkg = card.getAttribute("data-package");
    const checkbox = card.querySelector("md-checkbox");
    checkbox.classList.remove("checkbox-checked-generate", "checkbox-checked-hack");
    if (!checkbox.checked) return;
    if (ommegaTargetModes.get(pkg) === "strongbox") {
      checkbox.classList.add("checkbox-checked-generate");
    } else if (ommegaTargetModes.get(pkg) === "tee") {
      checkbox.classList.add("checkbox-checked-hack");
    }
  });
};

document.getElementById("save").onclick = async () => {
  const selected = new Set(
    Array.from(se.querySelectorAll("md-checkbox"))
      .filter(box => box.checked)
      .map(box => box.closest(".card").getAttribute("data-package"))
      .filter(pkg => /^[A-Za-z0-9_.]+$/.test(pkg))
  );
  Dl.forEach(pkg => selected.add(pkg));
  for (const pkg of [...ommegaTargetModes.keys()]) {
    if (!selected.has(pkg)) ommegaTargetModes.delete(pkg);
  }
  const targetBody = [...selected].sort().join("\n") + "\n";
  const policyBody = ommegaTargetSecurityToml(selected);
  const command = `
    set -e
    dir=/data/adb/ommega/ommegadata
    mkdir -p "$dir"
    cat > "$dir/target.txt.tmp" << 'OMMEGA_TARGET_EOF'
${targetBody}OMMEGA_TARGET_EOF
    cat > "$dir/target-security.toml.tmp" << 'OMMEGA_POLICY_EOF'
${policyBody}OMMEGA_POLICY_EOF
    chmod 0644 "$dir/target.txt.tmp" "$dir/target-security.toml.tmp"
    chown 1017:1017 "$dir/target.txt.tmp" "$dir/target-security.toml.tmp" 2>/dev/null || true
    mv "$dir/target-security.toml.tmp" "$dir/target-security.toml"
    mv "$dir/target.txt.tmp" "$dir/target.txt"
  `;
  const {errno, stderr} = await _(command);
  if (errno === 0) {
    y("prompt_saved_target");
    qt();
  } else {
    console.error("target policy save failed:", stderr);
    y("prompt_save_error", false);
  }
};

const ommegaRemoteOptions = document.querySelector(".remote-config-options");
const ommegaDisableLabel = document.createElement("label");
ommegaDisableLabel.className = "config-option";
ommegaDisableLabel.style.cssText = "display:flex;align-items:center;gap:4px";
ommegaDisableLabel.innerHTML = '<md-checkbox id="remote-config-disable-native-strongbox"></md-checkbox><span data-i18n="remote_config_disable_native_strongbox"></span>';
ommegaRemoteOptions?.appendChild(ommegaDisableLabel);
const ommegaDisableNativeStrongbox = document.getElementById("remote-config-disable-native-strongbox");
const ommegaBaseLoadRemoteConfig = loadRemoteConfig;
loadRemoteConfig = async function () {
  await ommegaBaseLoadRemoteConfig();
  const {stdout} = await _(`cat ${CONFIG_PATH} 2>/dev/null || true`);
  const match = stdout.match(/^disable_native_strongbox:\s*(.+)$/mi);
  ommegaDisableNativeStrongbox.checked = !!match && /^(1|true|yes|on)$/i.test(match[1].trim());
};

ommegaRebind("save-remote-config", async () => {
  const current = await _(`cat ${CONFIG_PATH} 2>/dev/null || true`);
  const localHw = current.stdout.match(/^local_hw:\s*(.+)$/mi)?.[1]?.trim() || "false";
  const lines = [];
  const url = RemoteConfigUrl.value.trim();
  const deviceId = RemoteConfigDeviceId.value.trim();
  const token = RemoteConfigToken.value.trim();
  if (url) lines.push(`url: ${url}`);
  if (deviceId) lines.push(`device_id: ${deviceId}`);
  const tlsPin = RemoteConfigTlsPin.value.replace(/\s+/g, "");
  if (tlsPin && !ommegaTlsPinsValid(tlsPin)) {
    y("remote_config_tls_pin_invalid", false);
    return;
  }
  if (token) lines.push(`token: ${token}`);
  lines.push(`remote: ${RemoteConfigRemote.checked}`);
  lines.push(`local_hw: ${localHw}`);
  lines.push(`tls_insecure: ${RemoteConfigTlsInsecure.checked}`);
  if (tlsPin) lines.push(`tls_pin_sha256: ${tlsPin}`);
  lines.push(`disable_native_strongbox: ${ommegaDisableNativeStrongbox.checked}`);
  const body = lines.join("\n") + "\n";
  const encodedBody = ommegaUtf8Base64(body);
  const {errno, stderr} = await _(`
    set -e
    dir=/data/adb/ommega/ommegadata
    mkdir -p "$dir"
    printf '%s' '${encodedBody}' | base64 -d > "$dir/config.tmp"
    chmod 0644 "$dir/config.tmp"
    chown 1017:1017 "$dir/config.tmp" 2>/dev/null || true
    mv "$dir/config.tmp" "$dir/config"
  `);
  if (errno === 0) {
    y("remote_config_save_success");
    RemoteConfigDialog.close();
  } else {
    console.error("remote config save failed:", stderr);
    y("remote_config_save_failed", false);
  }
});


// ── Ommega detector compatibility policy (target-compat.toml) ────────────────
// DEPRECATED: positive key ID compatibility is an obsolete workaround and its
// switch is no longer shown in Settings (OMMEGA_COMPAT_SETTING_SHOWN below).
// The reader, writer and refresh code stay so an existing target-compat.toml
// keeps parsing and the switch can be restored by flipping that constant; do
// not build new features on it.
// One global switch: every target app gets positive key ids, for clients that
// treat a non-positive key id as "unspecified". It is off by default, so the
// stock id distribution is kept until it is turned on.
// Applied by scripts/webui-patch.py to the prebuilt WebUI bundle.
const OMMEGA_TARGET_COMPAT = "/data/adb/ommega/ommegadata/target-compat.toml";
const OMMEGA_COMPAT_SETTING_SHOWN = false;
let ommegaCompatEnabled = false, ommegaCompatSaving = false, ommegaCompatRevision = 0;
let ommegaAppsBaseline = null;

// The modern shell supplies the shared bounded read bridge. Mutations keep the
// original bridge: a UI timeout must never interrupt or retry a device write.
function ommegaReadOnly(command) {
  const detail = {command, promise:null};
  if (typeof CustomEvent === "function") document.dispatchEvent(new CustomEvent("ommega-readonly", {detail}));
  if (detail.promise) return detail.promise;
  // Startup may precede the modern module. Bound only the wait for this read;
  // a late original callback settles its own promise and cannot repaint state.
  let timer;
  return Promise.race([_(command), new Promise(resolve => {
    timer = setTimeout(() => resolve({errno:1,stdout:"",stderr:ommegaUiLocalize("读取超时，请刷新重试。 / Read timed out. Refresh to retry."),timedOut:true}), 12000);
  })]).finally(() => clearTimeout(timer));
}

function ommegaAppSettingsSnapshot(packages) {
  const selected = [...new Set(packages)].sort();
  return JSON.stringify(selected.map(pkg => [pkg, ommegaTargetModes.get(pkg) || "global_default"]));
}

function ommegaAppsHaveChanges() {
  if (ommegaAppsBaseline === null) return false;
  // Keep loaded selections until their cards exist. Loading, filtering and
  // sorting the list must not look like an edit to the scope.
  const selected = new Set(Qe);
  for (const box of se.querySelectorAll("md-checkbox")) {
    const pkg = box.closest(".card")?.getAttribute("data-package");
    if (!pkg) continue;
    if (box.checked) selected.add(pkg);
    else selected.delete(pkg);
  }
  Dl.forEach(pkg => selected.add(pkg));
  return ommegaAppSettingsSnapshot(selected) !== ommegaAppsBaseline;
}

// modern.js is a separate module, so expose the result through a synchronous
// event rather than the visibility of the legacy Save button.
document.addEventListener("ommega-app-changes", event => {
  event.detail.dirty = ommegaAppsHaveChanges();
});

// Existing diagnostics keep their bilingual representation for tooling; the UI
// presents the matching half using the same resolved preference as the shell.
function ommegaUiLocalize(value) {
  let chinese = false;
  try {
    const preference = localStorage.getItem("trickyAddonLanguage");
    chinese = /^zh/i.test(preference && preference !== "default" ? preference : navigator.language);
  } catch (_) {}
  return String(value).split("\n").map(line => {
    const halves = line.split(/\s*\/ (?=[A-Za-z])/);
    return halves.length === 2 && /[\u3400-\u9fff]/.test(halves[0]) ? halves[chinese ? 0 : 1] : line;
  }).join("\n");
}
function ommegaUiLocalizeHtml(html) {
  return html.replace(/>([^<>]+)</g, (_, value) => ">" + ommegaUiLocalize(value) + "<");
}

function ommegaParseTargetCompat(contents) {
  let enabled = false;
  let inSection = false;
  for (const rawLine of String(contents || "").split(/\r?\n/)) {
    const line = rawLine.trim();
    if (line.startsWith("[")) {
      inSection = /^\[\s*(?:positive_key_id|"positive_key_id"|'positive_key_id')\s*\]\s*(?:#.*)?$/.test(line);
      continue;
    }
    if (!inSection || line === "" || line.startsWith("#")) continue;
    if (/^(?:enabled|"enabled"|'enabled')\s*=\s*true\b/.test(line)) enabled = true;
    // A legacy per-package list means the switch was on before it went global.
    if (/^(?:packages|"packages"|'packages')\s*=\s*\[.*["'][^"']+["']/.test(line)) enabled = true;
  }
  return enabled;
}

function ommegaTargetCompatToml(enabled) {
  return [
    "# Ommega detector compatibility policy, written by the WebUI.",
    "# Global switch: every target app gets positive key ids, which keeps",
    "# clients that treat a non-positive key id as unspecified working.",
    "version = 1",
    "",
    "[positive_key_id]",
    "enabled = " + (enabled ? "true" : "false"),
    "",
  ].join("\n");
}

function ommegaTargetCompatUpdate(original, enabled) {
  if (original === null) return ommegaTargetCompatToml(enabled);
  const lines = String(original).split("\n");
  let section = -1, inSection = false, enabledLine = -1, packagesLine = -1;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    if (!line || line.startsWith("#")) continue;
    if (line.startsWith("[")) {
      inSection = /^\[\s*(?:positive_key_id|"positive_key_id"|'positive_key_id')\s*\]\s*(?:#.*)?$/.test(line);
      if (inSection) {
        if (section !== -1) throw new Error("Duplicate positive_key_id section");
        section = i;
      }
      continue;
    }
    if (!inSection) continue;
    if (/^(?:enabled|"enabled"|'enabled')\s*=/.test(line)) {
      if (enabledLine !== -1 || !/^(?:enabled|"enabled"|'enabled')\s*=\s*(?:true|false)\s*(?:#.*)?$/.test(line)) throw new Error("Unsupported positive_key_id enabled value");
      enabledLine = i;
    } else if (/^(?:packages|"packages"|'packages')\s*=/.test(line)) {
      if (packagesLine !== -1 || !/^(?:packages|"packages"|'packages')\s*=\s*\[[^\]]*\]\s*(?:#.*)?$/.test(line)) throw new Error("Unsupported legacy package list");
      packagesLine = i;
    }
  }
  const newline = String(original).includes("\r\n") ? "\r" : "";
  if (packagesLine !== -1 && !enabled) lines[packagesLine] = lines[packagesLine].replace(/^(\s*(?:packages|"packages"|'packages')\s*=\s*)\[[^\]]*\]/, "$1[]");
  if (enabledLine !== -1) lines[enabledLine] = lines[enabledLine].replace(/^(\s*(?:enabled|"enabled"|'enabled')\s*=\s*)(true|false)/, "$1" + enabled);
  else if (section !== -1) lines.splice(section + 1, 0, "enabled = " + enabled + newline);
  else return String(original) + (String(original).endsWith("\n") ? "" : "\n") + "\n[positive_key_id]\nenabled = " + enabled + "\n";
  return lines.join("\n");
}

function ommegaCompatWriteCommand(original, enabled) {
  const before = original === null ? "M:" : "F:" + ommegaSoterRemoteBase64(original);
  const after = ommegaSoterRemoteBase64(ommegaTargetCompatUpdate(original, enabled));
  return ["set -e", 'ommega_compat_file="' + OMMEGA_TARGET_COMPAT + '"',
    'ommega_compat_tmp="$ommega_compat_file.$$"', 'trap \'rm -f "$ommega_compat_tmp"\' EXIT',
    'if [ ! -e "$ommega_compat_file" ]; then ommega_compat_current="M:"; elif [ -f "$ommega_compat_file" ]; then ommega_compat_current="F:$(base64 < "$ommega_compat_file" | tr -d \'\\r\\n\')"; else exit 1; fi',
    `[ "$ommega_compat_current" = '${before}' ] || { echo "Config changed; retry" >&2; exit 75; }`,
    "printf '%s' '" + after + "' | base64 -d > \"$ommega_compat_tmp\"",
    'chmod 0644 "$ommega_compat_tmp"', 'chown 1017:1017 "$ommega_compat_tmp"',
    'mv -f "$ommega_compat_tmp" "$ommega_compat_file"', 'trap - EXIT'].join("\n");
}

const ommegaBaseAppLoadCompat = Mi;
Mi = async function () {
  const {stdout} = await _('cat "' + OMMEGA_TARGET_COMPAT + '" 2>/dev/null || true');
  ommegaCompatEnabled = ommegaParseTargetCompat(stdout);
  const setting = document.getElementById("ommega-global-compat");
  if (setting && !setting.disabled) setting.checked = ommegaCompatEnabled;
  const result = await ommegaBaseAppLoadCompat();
  // A successful scope save reloads Mi; a failed save leaves this baseline.
  ommegaAppsBaseline = ommegaAppSettingsSnapshot(Qe);
  return result;
};

async function ommegaReadTargetCompat() {
  const result = await ommegaReadOnly('if [ ! -e "' + OMMEGA_TARGET_COMPAT + '" ]; then printf "M:"; elif [ -f "' + OMMEGA_TARGET_COMPAT + '" ]; then printf "F:"; base64 < "' + OMMEGA_TARGET_COMPAT + '"; else exit 1; fi');
  if (Number(result.errno) !== 0) throw new Error(result.stderr || "Could not read compatibility policy");
  const encoded = String(result.stdout).replace(/\s/g, "");
  if (encoded === "M:") return {original:null, enabled:false};
  if (!encoded.startsWith("F:")) throw new Error("Invalid compatibility policy response");
  const bytes = Uint8Array.from(atob(encoded.slice(2)), c => c.charCodeAt(0));
  const original = new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(bytes);
  ommegaTargetCompatUpdate(original, true); // Reject ambiguous policy syntax before displaying an editable state.
  return {original, enabled:ommegaParseTargetCompat(original)};
}

async function ommegaGlobalCompatChange() {
  const box = document.getElementById("ommega-global-compat");
  const status = document.getElementById("ommega-global-compat-status");
  if (!box || !status || box.disabled) return;
  const requested = box.checked;
  ommegaCompatSaving = true; ++ommegaCompatRevision;
  box.disabled = true;
  status.textContent = ommegaUiLocalize("正在保存… / Saving…");
  try {
    const before = await ommegaReadTargetCompat();
    const written = await _(ommegaCompatWriteCommand(before.original, requested));
    if (Number(written.errno) !== 0) throw new Error(written.stderr || "Write failed");
    const {enabled:actual} = await ommegaReadTargetCompat();
    if (actual !== requested) throw new Error("Saved policy did not match on readback");
    ommegaCompatEnabled = actual;
    status.textContent = ommegaUiLocalize("已保存，对所有调用者生效。 / Saved; applies to all callers.");
  } catch (error) {
    try { ({enabled:ommegaCompatEnabled} = await ommegaReadTargetCompat()); }
    catch (_) { ommegaCompatSaving = false; box.checked = ommegaCompatEnabled; box.disabled = true; status.textContent = ommegaUiLocalize("读取失败，请刷新后重试。 / Read failed; refresh and try again."); return; }
    status.textContent = ommegaUiLocalize("保存失败 / Save failed") + ": " + error.message;
  }
  box.checked = ommegaCompatEnabled;
  box.disabled = false;
  ommegaCompatSaving = false;
}

async function ommegaInstallGlobalCompat() {
  const slot = document.getElementById("om-compat-settings-slot");
  if (!slot || typeof slot.appendChild !== "function" || document.getElementById("ommega-global-compat")) return;
  const panel = document.createElement("section");
  panel.className = "om-action om-compat-settings";
  panel.innerHTML = ommegaUiLocalizeHtml('<label for="ommega-global-compat"><span><strong>正数密钥 ID 兼容 / Positive key ID compatibility</strong><small>对所有调用者生效 / Applies to all callers</small></span><input id="ommega-global-compat" type="checkbox" role="switch" disabled></label><div id="ommega-global-compat-status" role="status" aria-live="polite">正在读取… / Loading…</div>');
  slot.appendChild(panel);
  const box = document.getElementById("ommega-global-compat");
  const status = document.getElementById("ommega-global-compat-status");
  box.addEventListener("change", ommegaGlobalCompatChange);
  try {
    ({enabled:ommegaCompatEnabled} = await ommegaReadTargetCompat());
    box.checked = ommegaCompatEnabled;
    box.disabled = false;
    status.textContent = "";
  } catch (error) { status.textContent = ommegaUiLocalize("读取失败 / Could not read settings") + ": " + error.message; }
}
// Deprecated setting: kept but not mounted (see the section header).
if (OMMEGA_COMPAT_SETTING_SHOWN && typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaInstallGlobalCompat);

// ── Ommega relay verdict (remote-health.json) ───────────────────────────────
// The keymint daemon records the last relay verdict, but this prebuilt bundle
// never read it: a server-side 401 or 429 stayed invisible and users retried the
// "enable remote" checkbox instead. Show the recorded cause in the remote config
// dialog, directly below that checkbox.
const OMMEGA_REMOTE_HEALTH = "/data/misc/keystore/ommega/remote-health.json";

function ommegaHealthAdvice(kind) {
  if (kind === "attestation") {
    return "证书链验证或密钥保存失败。 / Certificate validation or key storage failed.";
  }
  if (kind === "unauthorized") {
    return "服务器拒绝了这个 Token（HTTP 401/403）。请检查 Token 与卡片有效期；" +
      "重新勾选 enable remote 不会改变结果。 / The server rejected this token " +
      "(HTTP 401/403). Check the token and card expiry; toggling enable remote " +
      "will not change the outcome.";
  }
  if (kind === "throttled") {
    return "服务器正在限流或暂时不可用（HTTP 429/503）。它会自行恢复，不需要操作。 / " +
      "The server is throttling or temporarily unavailable (HTTP 429/503). " +
      "It recovers on its own; no action needed.";
  }
  if (kind === "transport") {
    return "连不上服务器。请检查 URL 和网络。 / Could not reach the server. " +
      "Check the URL and the network.";
  }
  return "服务器返回了错误。详见下方状态码与消息。 / The server returned an error. " +
    "See the status code and message below.";
}

function ommegaHealthStamp(unix) {
  const seconds = Number(unix);
  if (!seconds || seconds <= 0) return "";
  try {
    return new Date(seconds * 1000).toLocaleString();
  } catch (error) {
    return String(seconds);
  }
}

// Renders the recorded verdict, or "" when the daemon has recorded nothing yet.
// A failure is named as the last one seen, together with when the relay last
// worked: the daemon rewrites the snapshot only when the state flips, so the
// file must not be presented as a live probe result.
function ommegaHealthReport(health) {
  if (!health || typeof health !== "object") return "";
  const okUnix = Number(health.last_ok_unix) || 0;
  const errUnix = Number(health.last_error_unix) || 0;
  if (okUnix <= 0 && errUnix <= 0) return "";
  if (errUnix <= 0 || okUnix > errUnix) {
    const at = ommegaHealthStamp(okUnix);
    const lines = [
      "中继状态：正常（最近一次成功 " + at + "） / Relay status: OK (last success " + at + ")",
    ];
    if (errUnix > 0) {
      // Recovered, but the earlier failure is still worth naming: it is the
      // difference between "never had a problem" and "had one and recovered".
      const status = Number(health.last_status) || 0;
      const suffix = status > 0 ? "（HTTP " + status + "）" : "";
      lines.push("此前失败于 / Earlier failure at " + ommegaHealthStamp(errUnix) + suffix);
    }
    return lines.join("\n");
  }
  const lines = [
    "最近一次中继失败 / Last relay failure: " + ommegaHealthStamp(errUnix),
    ommegaHealthAdvice(health.last_kind),
  ];
  const status = Number(health.last_status) || 0;
  if (status > 0) lines.push("HTTP " + status);
  if (health.last_message) {
    lines.push("服务器消息 / Server message: " + String(health.last_message));
  }
  if (okUnix > 0) {
    lines.push("此前成功于 / Last success at " + ommegaHealthStamp(okUnix));
  }
  return lines.join("\n");
}

function ommegaHealthPanel() {
  let panel = document.getElementById("remote-health");
  if (panel) return panel;
  const content = document.querySelector(".remote-config-content");
  if (!content) return null;
  panel = document.createElement("div");
  panel.id = "remote-health";
  panel.style.cssText = "margin-top:4px;font-size:12px;line-height:1.5;" +
    "white-space:pre-wrap;word-break:break-word;opacity:.85";
  content.appendChild(panel);
  return panel;
}

async function ommegaRefreshHealth() {
  const panel = ommegaHealthPanel();
  if (!panel) return;
  let report = "";
  try {
    const {errno, stdout, stderr} = await ommegaReadOnly(`cat "${OMMEGA_REMOTE_HEALTH}" 2>/dev/null || true`);
    if (errno !== 0) throw new Error(stderr || "Could not read relay status");
    const raw = String(stdout === undefined || stdout === null ? "" : stdout).trim();
    if (errno === 0 && raw !== "") report = ommegaHealthReport(JSON.parse(raw));
  } catch (error) {
    // A half-written or malformed snapshot must not read as "nothing to report".
    report = "无法读取中继状态（remote-health.json 解析失败） / " +
      "Could not read the relay status (remote-health.json is unreadable).";
  }
  panel.textContent = ommegaUiLocalize("KeyMint 远程中继 / KeyMint remote relay") + "\n" + ommegaUiLocalize(report === ""
    ? "中继状态：暂无失败记录 / Relay status: no failures recorded yet."
    : report);
}

// Refresh whenever the remote config dialog opens. typeof keeps the glue safe
// in a context without the bundle's globals (the CI harness evaluates it that way).
if (typeof loadRemoteConfig === "function") {
  const ommegaBaseLoadRemoteConfigHealth = loadRemoteConfig;
  loadRemoteConfig = async function () {
    await ommegaBaseLoadRemoteConfigHealth();
    await ommegaRefreshHealth();
  };
}

// ── Ommega software Soter TA switch (local Soter checks) ─────────────────────
// The vendor AIDL HAL vendor.qti.hardware.soter.ISoter/default is a thin proxy
// over a Qualcomm TA in the secure world. When that applet cannot run, every
// Soter call fails and applications that use Soter as a local integrity probe
// read the device as tampered with. The module's soterta.sh watchdog answers
// those calls from a software TA while the stock HAL is stopped.
//
// The software TA owns the native HAL name in both modes. Its own remote.conf
// selects local material or a separate SOTER relay without changing the
// Integrity relay configuration managed by the other dialog.
const OMMEGA_SOTERTA_DIR = "/data/adb/ommega/soterta";
const OMMEGA_SOTERTA_FLAG = OMMEGA_SOTERTA_DIR + "/enabled";
const OMMEGA_SOTERTA_STATUS = OMMEGA_SOTERTA_DIR + "/status.json";
const OMMEGA_SOTER_REMOTE_CONFIG = OMMEGA_SOTERTA_DIR + "/remote.conf";
// The watchdog rewrites status.json on every change and otherwise every 30 s, so
// an old stamp means the watchdog is gone, not that nothing happened.
const OMMEGA_SOTERTA_STALE = 120;

function ommegaSotertaParseJson(text) {
  const raw = String(text === undefined || text === null ? "" : text).trim();
  if (raw === "") return null;
  try {
    const value = JSON.parse(raw);
    return value && typeof value === "object" ? value : null;
  } catch (error) {
    return null;
  }
}

function ommegaSotertaStamp(unix) {
  const seconds = Number(unix) || 0;
  if (seconds <= 0) return "";
  try {
    return new Date(seconds * 1000).toLocaleString();
  } catch (error) {
    return String(seconds);
  }
}

function ommegaSotertaStale(status) {
  const updated = Number(status && status.updated) || 0;
  if (updated <= 0) return true;
  return Math.floor(Date.now() / 1000) - updated > OMMEGA_SOTERTA_STALE;
}

// The only command this panel has to run. Writing the flag is enough: the
// watchdog notices it within a couple of seconds and does the takeover itself.
function ommegaSotertaSwitchCommand(on) {
  if (!on) return 'rm -f "' + OMMEGA_SOTERTA_FLAG + '"';
  return [
    "set -e",
    'mkdir -p "' + OMMEGA_SOTERTA_DIR + '"',
    'date +%s > "' + OMMEGA_SOTERTA_FLAG + '.tmp"',
    'chmod 0600 "' + OMMEGA_SOTERTA_FLAG + '.tmp"',
    'mv "' + OMMEGA_SOTERTA_FLAG + '.tmp" "' + OMMEGA_SOTERTA_FLAG + '"',
  ].join("\n");
}

// What the panel can honestly say. `known` is false only when the flag could not
// be read at all, which is not the same as "off".
function ommegaSotertaReport(known, enabled, status) {
  if (!known) {
    return "无法读取开关状态（soterta 目录不可访问）/ " +
      "Could not read the switch state (the soterta directory is not accessible).";
  }
  const lines = [];
  lines.push(enabled
    ? "开关：已启用 / Switch: on"
    : "开关：已停用 / Switch: off");

  if (!enabled) {
    lines.push("软件 TA：未运行 / Software Soter TA: not running");
    if (status && status.owner === "us") {
      lines.push("原厂 HAL：仍被接管，看门狗还没回滚 / " +
        "Stock HAL: still taken over; the watchdog has not rolled back yet");
    } else {
      lines.push("原厂 HAL：在跑，Soter 维持现状（本地检查会失败）/ " +
        "Stock HAL: serving; Soter stays as it is (local checks fail)");
    }
    return lines.join("\n");
  }

  if (!status) {
    lines.push("软件 TA：已请求启用，等待看门狗上报 / " +
      "Software Soter TA: requested; waiting for the watchdog to report");
    lines.push("看门狗：还没有状态文件（模块装好后是否重启过？）/ " +
      "Watchdog: no status file yet (has the module been restarted since install?)");
    return lines.join("\n");
  }

  const mode = status.mode || "-";
  const pid = status.pid || "-";
  lines.push(status.running
    ? "软件 TA：运行中（mode=" + mode + "，pid=" + pid + "）/ Software Soter TA: running (mode=" +
      mode + ", pid=" + pid + ")"
    : "软件 TA：未运行 / Software Soter TA: not running");
  if (status.owner === "us") {
    lines.push("原厂 HAL：已停止（服务名已接管）/ Stock HAL: stopped (service name taken over)");
  } else if (status.hal === "running") {
    lines.push("原厂 HAL：在跑（接管尚未完成）/ Stock HAL: serving (takeover not finished)");
  } else {
    lines.push("原厂 HAL：" + (status.hal || "unknown") + " / Stock HAL: " + (status.hal || "unknown"));
  }
  if (status.device_id && status.device_id !== "-") {
    lines.push("本地账本设备 ID：" + status.device_id + "（账本：" +
      (status.ledger ? "已就绪" : "缺失，下次启动会重建") + "）/ Local ledger device id: " +
      status.device_id + " (ledger: " +
      (status.ledger ? "ready" : "missing; it is regenerated on the next start") + ")");
  }
  if (Number(status.id_changed) === 1) {
    lines.push("⚠ 设备 ID 变过：" + (status.id_note || "?") +
      " / the device id changed (" + (status.id_note || "?") +
      "); every client that remembers this device will see a new one");
  }
  const stamp = ommegaSotertaStamp(status.updated);
  if (stamp !== "") {
    lines.push(ommegaSotertaStale(status)
      ? "看门狗：自 " + stamp + " 起没有更新，可能已经停了 / Watchdog: nothing since " + stamp + "; it may be down"
      : "看门狗：" + stamp + " 更新 / Watchdog: updated " + stamp);
  }
  const failures = Number(status.failures) || 0;
  if (failures > 0) {
    lines.push("启动失败：" + failures + " 次（看门狗会继续重试）/ Start failures: " + failures +
      " (the watchdog keeps retrying)");
  }
  if (status.note) lines.push(String(status.note));
  return lines.join("\n");
}

// One round trip: the flag marker first, then the published status.
async function ommegaSotertaRead() {
  const {errno, stdout, stderr} = await ommegaReadOnly(
    'if [ -f "' + OMMEGA_SOTERTA_FLAG + '" ]; then echo OMMEGA_FLAG=1; else echo OMMEGA_FLAG=0; fi\n' +
    'cat "' + OMMEGA_SOTERTA_STATUS + '" 2>/dev/null'
  );
  if (errno && !String(stdout).startsWith("OMMEGA_FLAG=")) throw new Error(stderr || "Could not read Soter state");
  const text = String(stdout === undefined || stdout === null ? "" : stdout);
  const lines = text.split(/\r?\n/);
  const marker = (lines.shift() || "").trim();
  const match = marker.match(/^OMMEGA_FLAG=([01])$/);
  return {
    known: !!match,
    enabled: match ? match[1] === "1" : false,
    status: ommegaSotertaParseJson(lines.join("\n")),
  };
}

async function ommegaSotertaRefresh(pending) {
  const report = document.getElementById("ommega-soterta-report");
  const box = document.getElementById("ommega-soterta-enabled");
  const refresh = document.getElementById("ommega-soterta-refresh");
  if (!report) return;
  if (refresh) { refresh.disabled = true; refresh.setAttribute?.("aria-busy", "true"); }
  try {
    const state = await ommegaSotertaRead();
    if (box) box.checked = state.enabled;
    const lines = [ommegaSotertaReport(state.known, state.enabled, state.status)];
    if (pending) lines.push("开关已写入，看门狗会在几秒内接管（要先停掉原厂 HAL）/ " +
      "Switch written; the watchdog applies it within a few seconds (it stops the stock HAL first).");
    report.textContent = ommegaUiLocalize(lines.join("\n\n"));
  } catch (error) {
    report.textContent = ommegaUiLocalize("读取 Soter 状态失败 / Could not read the Soter state") + ": " + error;
  } finally {
    if (refresh) { refresh.disabled = false; refresh.setAttribute?.("aria-busy", "false"); }
  }
}

// The flag is the request; the watchdog reacts within its poll interval and the
// takeover itself takes a few seconds (it stops a live HAL first), so the panel
// samples twice instead of pretending the switch is instant.
const OMMEGA_SOTERTA_REFRESH_MS = [3000, 9000];

async function ommegaSotertaApply() {
  const box = document.getElementById("ommega-soterta-enabled");
  const report = document.getElementById("ommega-soterta-report");
  const on = !!(box && box.checked);
  if (report) report.textContent = ommegaUiLocalize("正在写入开关… / Writing the switch…");
  let errno = 1;
  let stderr = "";
  try {
    const result = await _(ommegaSotertaSwitchCommand(on));
    errno = Number(result && result.errno);
    stderr = String((result && result.stderr) || "");
  } catch (error) {
    stderr = String(error);
  }
  if (errno !== 0) {
    if (report) {
      report.textContent = "写入开关失败（errno=" + errno + "）/ Failed to write the switch (errno=" + errno + ")\n" +
        stderr.trim();
    }
    return;
  }
  // The flag is only the request; the watchdog publishes the result a moment later.
  await new Promise(resolve => setTimeout(resolve, OMMEGA_SOTERTA_REFRESH_MS[0]));
  await ommegaSotertaRefresh(true);
  const second = OMMEGA_SOTERTA_REFRESH_MS[1] - OMMEGA_SOTERTA_REFRESH_MS[0];
  await new Promise(resolve => setTimeout(resolve, second));
  await ommegaSotertaRefresh(false);
}

function ommegaSotertaDialog() {
  const existing = document.getElementById("ommega-soterta-dialog");
  if (existing) return existing;
  const wrapper = document.querySelector(".dialog-wrapper");
  if (!wrapper || typeof document.createElement !== "function") return null;
  const dialog = document.createElement("md-dialog");
  dialog.id = "ommega-soterta-dialog";
  dialog.className = "text-field-dialog";
  dialog.style.cssText = "max-width:min(560px,calc(100vw - 24px));max-height:calc(100dvh - 24px)";
  dialog.innerHTML =
    '<div slot="headline">Soter HAL</div>' +
    '<div slot="content" style="display:flex;flex-direction:column;gap:12px;max-height:min(60dvh,520px);min-height:0;overflow-y:auto;overscroll-behavior:contain;padding-bottom:20px">' +
      '<div id="ommega-soterta-report" style="font-size:12px;line-height:1.5;white-space:pre-wrap;word-break:break-word;opacity:.85"></div>' +
      '<button type="button" id="ommega-soterta-refresh" class="text-button" style="align-self:flex-end">刷新 / Refresh</button>' +
      '<label class="config-option sheet-switch-row"><span class="toggle-copy"><strong>启用软件 TA / Enable software TA</strong></span><span class="switch"><input id="ommega-soterta-enabled" type="checkbox" role="switch"><span></span></span></label>' +
      '<div style="font-size:11px;line-height:1.4;opacity:.7">' +
        '软件 TA 接管原生 Soter HAL。远程关闭时使用本地自洽账本；远程开启后使用下方独立服务器，远程失败不会混用本地密钥。 / ' +
        'The software TA owns the native HAL. Remote off uses its local ledger; remote on uses the separate server below and fails closed if that relay fails.' +
      '</div>' +
      '<label class="config-option sheet-switch-row"><span class="toggle-copy"><strong>Soter 远程中继 / Remote Soter relay</strong></span><span class="switch"><input id="ommega-soter-remote-enabled" type="checkbox" role="switch"><span></span></span></label>' +
      '<md-outlined-text-field id="ommega-soter-remote-url" label="Soter 服务器 URL" type="url"></md-outlined-text-field>' +
      '<md-outlined-text-field id="ommega-soter-remote-device" label="Soter B 设备 ID"></md-outlined-text-field>' +
      '<md-outlined-text-field id="ommega-soter-remote-token" label="Soter Token" type="password"></md-outlined-text-field>' +
      '<md-outlined-text-field id="ommega-soter-remote-uid-map" label="UID 映射（A=B，可留空）"></md-outlined-text-field>' +
      '<label class="config-option sheet-switch-row"><span class="toggle-copy"><strong>允许自签 TLS 证书 / Accept self-signed TLS</strong></span><span class="switch"><input id="ommega-soter-remote-tls-insecure" type="checkbox" role="switch"><span></span></span></label>' +
      '<div id="ommega-soter-remote-result" style="font-size:12px;white-space:pre-wrap;word-break:break-word"></div>' +
    '</div>' +
    '<div slot="actions">' +
      '<button type="button" id="ommega-soter-remote-save" class="primary-button">保存 / Save</button>' +
      '<button type="button" id="ommega-soterta-close" class="secondary-button">关闭 / Close</button>' +
    '</div>';
  dialog.innerHTML = ommegaUiLocalizeHtml(dialog.innerHTML);
  const englishLabels = {url:"Soter server URL",device:"Soter B device ID","uid-map":"UID mapping (A=B, optional)"};
  if (ommegaUiLocalize("中文 / English") === "English") {
    for (const [key, label] of Object.entries(englishLabels)) dialog.querySelector("#ommega-soter-remote-" + key)?.setAttribute("label", label);
  }
  wrapper.appendChild(dialog);
  const box = dialog.querySelector("#ommega-soterta-enabled");
  if (box) box.addEventListener("click", () => { ommegaSotertaApply(); });
  const refresh = dialog.querySelector("#ommega-soterta-refresh");
  if (refresh) refresh.addEventListener("click", () => { ommegaSotertaRefresh(false); });
  const saveRemote = dialog.querySelector("#ommega-soter-remote-save");
  if (saveRemote) saveRemote.addEventListener("click", () => { ommegaSoterRemoteSave(); });
  const close = dialog.querySelector("#ommega-soterta-close");
  if (close) close.addEventListener("click", () => { dialog.close(); });
  return dialog;
}

function ommegaSotertaOpen() {
  const dialog = ommegaSotertaDialog();
  if (!dialog) return Promise.resolve();
  if (typeof dialog.show === "function") dialog.show();
  return Promise.all([ommegaSotertaRefresh(false), ommegaSoterRemoteLoad()]);
}

function ommegaSotertaInstallMenu() {
  if (document.getElementById("ommega-soterta")) return;
  const anchor = document.getElementById("remote-config");
  if (!anchor || typeof anchor.insertAdjacentElement !== "function") return;
  const item = document.createElement("md-menu-item");
  item.id = "ommega-soterta";
  item.className = "automation-menu-item";
  item.innerHTML = '<div slot="headline">Soter 原生 HAL 与远程中继 / Native Soter HAL and relay</div>' +
    '<md-icon slot="end">fingerprint</md-icon>';
  item.innerHTML = ommegaUiLocalizeHtml(item.innerHTML);
  item.addEventListener("click", () => {
    // md-menu closes itself when an item is activated; close() is only the nudge
    // for elements that need one.
    const menu = document.getElementById("menu-options");
    if (menu && typeof menu.close === "function") menu.close();
    ommegaSotertaOpen();
  });
  anchor.insertAdjacentElement("afterend", item);
}

ommegaSotertaInstallMenu();

function ommegaSoterRemoteParse(raw) {
  const out = {enabled: false, url: "", token: "", device_id: "", uid_map: "", tls_insecure: false};
  for (const line of String(raw || "").split(/\r?\n/)) {
    const trimmed = line.trim();
    if (!trimmed || trimmed.startsWith("#")) continue;
    const at = trimmed.indexOf("=");
    if (at < 0) continue;
    const key = trimmed.slice(0, at).trim();
    const value = trimmed.slice(at + 1).trim();
    if (!(key in out)) continue;
    if (key === "enabled" || key === "tls_insecure") out[key] = /^(1|true|yes|on)$/i.test(value);
    else out[key] = value;
  }
  return out;
}

function ommegaSoterRemoteField(id) {
  const element = document.getElementById("ommega-soter-remote-" + id);
  return element ? element.value.trim() : "";
}

async function ommegaSoterRemoteLoad() {
  const result = document.getElementById("ommega-soter-remote-result");
  try {
    const {errno, stdout, stderr} = await ommegaReadOnly('cat "' + OMMEGA_SOTER_REMOTE_CONFIG + '" 2>/dev/null || true');
    if (errno) throw new Error(stderr || "Could not read Soter relay config");
    const cfg = ommegaSoterRemoteParse(stdout);
    for (const key of ["url", "token", "uid_map"]) {
      const element = document.getElementById("ommega-soter-remote-" + key.replaceAll("_", "-"));
      if (element) element.value = cfg[key];
    }
    const device = document.getElementById("ommega-soter-remote-device");
    if (device) device.value = cfg.device_id;
    for (const key of ["enabled", "tls_insecure"]) {
      const element = document.getElementById("ommega-soter-remote-" + key.replaceAll("_", "-"));
      if (element) element.checked = cfg[key];
    }
    if (result) result.textContent = ommegaUiLocalize(cfg.enabled
      ? "Soter 使用独立远程服务器；原生 HAL 仍由软件 TA 接管。 / Soter uses a separate relay server; the software TA still owns the HAL."
      : "Soter 远程已关闭；软件 TA 使用本地账本。 / Remote Soter is off; the software TA uses its local ledger.");
  } catch (error) {
    if (result) result.textContent = "读取 Soter 远程配置失败 / Could not read Soter relay config: " + error;
  }
}

function ommegaSoterRemoteBase64(text) {
  const bytes = new TextEncoder().encode(text);
  let binary = "";
  for (const byte of bytes) binary += String.fromCharCode(byte);
  return btoa(binary);
}

async function ommegaSoterRemoteSave() {
  const result = document.getElementById("ommega-soter-remote-result");
  const enabled = !!document.getElementById("ommega-soter-remote-enabled")?.checked;
  const tls = !!document.getElementById("ommega-soter-remote-tls-insecure")?.checked;
  const url = ommegaSoterRemoteField("url");
  const token = ommegaSoterRemoteField("token");
  const device = ommegaSoterRemoteField("device");
  const uidMap = ommegaSoterRemoteField("uid-map");
  const values = [url, token, device, uidMap];
  if (values.some(value => /[\r\n]/.test(value))) {
    if (result) result.textContent = ommegaUiLocalize("配置中不能有换行 / Newlines are not allowed.");
    return;
  }
  if (enabled) {
    let validUrl = false;
    try {
      const parsed = new URL(url);
      validUrl = ["http:", "https:"].includes(parsed.protocol) && !!parsed.hostname && !parsed.username && !parsed.password;
    } catch (error) { /* invalid URL */ }
    if (!validUrl || !token || !device) {
      if (result) result.textContent = ommegaUiLocalize("启用前请填写 HTTP(S) URL、Token 和 B 设备 ID。 / Enter an HTTP(S) URL, token and B device ID before enabling.");
      return;
    }
  }
  const contents = [
    "enabled=" + enabled,
    "url=" + url,
    "token=" + token,
    "device_id=" + device,
    "tls_insecure=" + tls,
    "uid_map=" + uidMap,
    "",
  ].join("\n");
  // Only base64 characters enter the shell command; no token or URL is ever
  // interpolated as shell syntax. Same-directory rename makes reads atomic.
  const encoded = ommegaSoterRemoteBase64(contents);
  const command = [
    "set -e",
    "umask 077",
    'mkdir -p "' + OMMEGA_SOTERTA_DIR + '"',
    "printf '%s' '" + encoded + "' | base64 -d > '" + OMMEGA_SOTER_REMOTE_CONFIG + ".tmp'",
    'chmod 0600 "' + OMMEGA_SOTER_REMOTE_CONFIG + '.tmp"',
    'mv -f "' + OMMEGA_SOTER_REMOTE_CONFIG + '.tmp" "' + OMMEGA_SOTER_REMOTE_CONFIG + '"',
  ].join("\n");
  if (result) result.textContent = ommegaUiLocalize("正在保存 Soter 远程配置… / Saving Soter relay config…");
  try {
    const response = await _(command);
    if (Number(response.errno) !== 0) throw new Error(String(response.stderr || "write failed"));
    if (result) result.textContent = enabled
      ? "Soter 远程配置已保存；软件 TA 下一笔调用起生效。Integrity 服务器设置未改动。"
      : "Soter 远程已关闭；软件 TA 下一笔调用起使用本地账本。";
  } catch (error) {
    if (result) result.textContent = "保存失败 / Save failed: " + error;
  }
}


// Global scope reuses [filter].enabled in injector.toml: false means all regular
// applications and exactly bound UID-1000 apps, excluding core system services.
// The saved target lists and per-app policies are never rewritten by this switch.
const OMMEGA_SCOPE_CONFIG = "/data/adb/ommega/ommegadata/injector.toml";
let ommegaGlobalScopeEnabled = false;
let ommegaGlobalScopeKnown = false;
let ommegaGlobalScopePending = false;
let ommegaGlobalScopeMessage = "";

function ommegaScopeSetting(contents) {
  const lines = String(contents).split("\n");
  let section = -1;
  let index = -1;
  let inFilter = false;
  let match = null;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    if (!line || line.startsWith("#")) continue;
    // Do not mistake a table-looking line inside a multiline value for a table.
    if (line.includes('"""') || line.includes("'''")) {
      throw new Error("Multiline TOML values require editing injector.toml directly");
    }
    if (line.startsWith("[")) {
      inFilter = /^\[\s*(?:filter|"filter"|'filter')\s*\]\s*(?:#.*)?$/.test(line);
      if (inFilter) {
        if (section !== -1) throw new Error("Duplicate filter table");
        section = i;
      }
      continue;
    }
    if (inFilter && /^(?:enabled|"enabled"|'enabled')\s*=/.test(line)) {
      if (index !== -1) throw new Error("Duplicate filter.enabled");
      match = lines[i].match(/^(\s*(?:enabled|"enabled"|'enabled')\s*=\s*)(true|false)([ \t]*(?:#[^\r]*)?\r?)$/);
      if (!match) throw new Error("Invalid filter.enabled");
      index = i;
    }
  }
  return {lines, section, index, match, global: !!match && match[2] === "false"};
}

function ommegaScopeConfig(contents, global) {
  const parsed = ommegaScopeSetting(contents);
  const value = global ? "false" : "true";
  if (parsed.index !== -1) {
    parsed.lines[parsed.index] = parsed.match[1] + value + parsed.match[3];
  } else if (parsed.section !== -1) {
    parsed.lines.splice(parsed.section + 1, 0, "enabled = " + value +
      (parsed.lines[parsed.section].endsWith("\r") ? "\r" : ""));
  } else {
    return String(contents) + (String(contents).endsWith("\n") ? "" : "\n") +
      "\n[filter]\nenabled = " + value + "\n";
  }
  return parsed.lines.join("\n");
}

function ommegaScopeWriteCommand(contents, global) {
  const before = ommegaSoterRemoteBase64(contents);
  const after = ommegaSoterRemoteBase64(ommegaScopeConfig(contents, global));
  return [
    "set -e",
    'ommega_scope_file="' + OMMEGA_SCOPE_CONFIG + '"',
    'ommega_scope_tmp="$ommega_scope_file.scope.$$"',
    'trap \'rm -f "$ommega_scope_tmp"\' EXIT',
    'ommega_scope_current=$(base64 < "$ommega_scope_file" | tr -d \'\\r\\n\')',
    `[ "$ommega_scope_current" = '${before}' ] || { echo "Config changed; retry" >&2; exit 75; }`,
    "printf '%s' '" + after + "' | base64 -d > \"$ommega_scope_tmp\"",
    'chmod 0644 "$ommega_scope_tmp"',
    'chown 1017:1017 "$ommega_scope_tmp"',
    'mv -f "$ommega_scope_tmp" "$ommega_scope_file"',
    "trap - EXIT",
  ].join("\n");
}

function ommegaScopeSync() {
  const box = document.getElementById("ommega-global-scope-enabled");
  const report = document.getElementById("ommega-global-scope-status");
  const list = document.getElementById("apps-list");
  if (!box || !report || !list) return;
  if (!ommegaGlobalScopePending) box.checked = ommegaGlobalScopeEnabled;
  box.disabled = !ommegaGlobalScopeKnown || ommegaGlobalScopePending;
  const unavailable = !ommegaGlobalScopeKnown || ommegaGlobalScopePending;
  list.inert = unavailable;
  list.setAttribute("aria-disabled", String(unavailable));
  list.style.opacity = unavailable ? "0.45" : "";
  list.style.pointerEvents = unavailable ? "none" : "";
  for (const id of ["select-all", "deselect-all", "select-denylist"]) {
    const control = document.getElementById(id);
    if (control) control.disabled = unavailable || ommegaGlobalScopeEnabled;
  }
  for (const id of ["deselect-unnecessary", "add-system-app", "save"]) {
    const control = document.getElementById(id);
    if (control) control.disabled = unavailable;
  }
  report.textContent = ommegaGlobalScopeMessage || ommegaUiLocalize(ommegaGlobalScopeEnabled
    ? "已开启：覆盖用户应用和普通系统应用，排除核心系统服务；target.txt 不参与作用域判断，单独作用域设置暂不生效。应用策略仍可使用。 / On: user apps and regular system apps are in scope; core system services are excluded. target.txt is ignored and individual scope is paused; app policies remain available."
    : "已关闭：按各应用的作用域开关生效。 / Off: each application's scope switch applies.");
}

async function ommegaScopeRead() {
  // The manager's exec bridge joins stdout lines and drops their terminators.
  // Transport the file as base64 so CRLF and the final newline survive exactly;
  // the atomic writer compares these original bytes before replacing the file.
  const result = await ommegaReadOnly('base64 < "' + OMMEGA_SCOPE_CONFIG + '"');
  if (Number(result.errno) !== 0) throw new Error(result.stderr || "Could not read injector.toml");
  const bytes = Uint8Array.from(atob(String(result.stdout).replace(/\s/g, "")), byte => byte.charCodeAt(0));
  const contents = new TextDecoder("utf-8", {fatal: true, ignoreBOM: true}).decode(bytes);
  const setting = ommegaScopeSetting(contents);
  ommegaGlobalScopeEnabled = setting.global;
  ommegaGlobalScopeKnown = true;
  return contents;
}

async function ommegaRefreshGlobalScope() {
  if (ommegaGlobalScopePending) return;
  try {
    await ommegaScopeRead();
    ommegaGlobalScopeMessage = "";
  } catch (error) {
    ommegaGlobalScopeKnown = false;
    ommegaGlobalScopeMessage = ommegaUiLocalize("无法读取作用域状态 / Could not read scope") + ": " + error.message;
  }
  ommegaScopeSync();
}

async function ommegaApplyGlobalScope() {
  if (ommegaGlobalScopePending || !ommegaGlobalScopeKnown) return;
  const requested = document.getElementById("ommega-global-scope-enabled").checked;
  ++ommegaTargetSnapshotGeneration;
  ommegaGlobalScopePending = true;
  ommegaGlobalScopeMessage = ommegaUiLocalize("正在保存… / Saving…");
  ommegaScopeSync();
  try {
    const contents = await ommegaScopeRead();
    const response = await _(ommegaScopeWriteCommand(contents, requested));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Write failed");
    await ommegaScopeRead();
    if (ommegaGlobalScopeEnabled !== requested) throw new Error("Scope readback did not match");
    ommegaGlobalScopeMessage = "";
  } catch (error) {
    try { await ommegaScopeRead(); } catch { ommegaGlobalScopeKnown = false; }
    ommegaGlobalScopeMessage = ommegaUiLocalize("保存失败 / Could not save scope") + ": " + error.message;
  } finally {
    ommegaGlobalScopePending = false;
    ommegaScopeSync();
    // Refresh the visible row labels after readback, not on a polling timer.
    if (typeof ommegaUpdateAppScope === "function") document.querySelectorAll?.("#apps-list .card[data-package]").forEach(ommegaUpdateAppScope);
  }
}

function ommegaInstallGlobalScope() {
  const list = document.getElementById("apps-list");
  const slot = document.getElementById("om-global-scope-slot");
  if (!list || !slot || typeof slot.appendChild !== "function" || document.getElementById("ommega-global-scope")) return false;
  const panel = document.createElement("section");
  panel.id = "ommega-global-scope";
  panel.style.cssText = "margin:10px 0;padding:14px 18px;border:1px solid var(--om-line,#bbb);border-radius:18px;" +
    "background:var(--om-surface,#eee);color:var(--om-ink,#222)";
  panel.innerHTML = ommegaUiLocalizeHtml('<style>#ommega-global-scope label{display:flex;align-items:center;gap:12px;min-height:48px;cursor:pointer}' +
    '#ommega-global-scope input{appearance:none;flex:none;width:48px;height:28px;border:2px solid currentColor;' +
    'border-radius:18px;position:relative;cursor:pointer;background:transparent;color:inherit}' +
    '#ommega-global-scope input:before{content:"";position:absolute;width:18px;height:18px;left:3px;top:3px;' +
    'border-radius:50%;background:currentColor;transition:transform .15s}' +
    '#ommega-global-scope input:checked{background:var(--md-sys-color-primary,#465b91);color:var(--md-sys-color-on-primary,#fff);border-color:var(--md-sys-color-primary,#465b91)}' +
    '#ommega-global-scope input:checked:before{transform:translateX(20px)}' +
    '#ommega-global-scope input:focus-visible{outline:3px solid var(--md-sys-color-primary,#465b91);outline-offset:4px}' +
    '#ommega-global-scope input:disabled{opacity:.5;cursor:wait}' +
    '@media(prefers-reduced-motion:reduce){#ommega-global-scope input:before{transition:none}}</style>' +
    '<label for="ommega-global-scope-enabled"><input type="checkbox" role="switch" id="ommega-global-scope-enabled" ' +
    'aria-describedby="ommega-global-scope-status" disabled><strong>全局作用域 / Global scope</strong></label>' +
    '<div id="ommega-global-scope-status" role="status" aria-live="polite" style="font-size:13px;line-height:1.5;margin-top:4px">正在读取… / Loading…</div>');
  slot.appendChild(panel);
  document.getElementById("ommega-global-scope-enabled").addEventListener("change", ommegaApplyGlobalScope);
  const save = document.getElementById("save");
  const baseSave = save.onclick;
  save.onclick = function (event) {
    if (!ommegaGlobalScopeKnown || ommegaGlobalScopePending) return;
    return baseSave ? baseSave.call(this, event) : undefined;
  };
  ommegaScopeSync();
  return true;
}

ommegaInstallGlobalScope();
if (typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaInstallGlobalScope);

// Runtime auth-signing policy. Kept outside the scope list, which is inert in
// global mode. App names are display-only; only validated package IDs persist.
const OMMEGA_AUTH_SIGNING = "/data/adb/ommega/ommegadata/data/auth-signing.toml";
const OMMEGA_AUTH_MODES = ["auto", "compatibility", "preserve"];
const OMMEGA_AUTH_KEYBOX_CONF = "/data/adb/ommega/ommegadata/data/auth-signing-keybox.conf";
let ommegaAuthKeyboxSource = "tee";
let ommegaAuthConfig = null;
let ommegaAuthOriginal = null;
let ommegaAuthBusy = false;
let ommegaAuthLoadingApps = false;
let ommegaAuthAppsLoaded = false;
let ommegaAuthDraft = "auto";
let ommegaAuthAppsDraft = null;
let ommegaAuthAppsOriginal = null;
let ommegaAuthInventory = [];
let ommegaAuthLimit = 40;
let ommegaAuthShowSystem = false;
let ommegaAuthSystemsLoaded = false;
let ommegaAuthAppSession = 0;

function ommegaAuthPackage(value) {
  return typeof value === "string" && value.length <= 255 &&
    /^[A-Za-z][A-Za-z0-9_]*(?:\.[A-Za-z][A-Za-z0-9_]*)+$/.test(value);
}

function ommegaAuthValidate(config) {
  if (!config || config.version !== 1 || !OMMEGA_AUTH_MODES.includes(config.default) ||
      !config.apps || Array.isArray(config.apps) || typeof config.apps !== "object" ||
      Object.keys(config.apps).length > 4096 ||
      Object.entries(config.apps).some(([pkg, mode]) => !ommegaAuthPackage(pkg) || !OMMEGA_AUTH_MODES.includes(mode))) {
    throw new Error("Invalid auth-signing configuration");
  }
  return config;
}

function ommegaAuthParse(contents) {
  if (contents === null) return {version: 1, default: "auto", apps: Object.create(null)};
  // An intentionally small schema. Reject unsupported/ambiguous TOML rather
  // than silently dropping settings written by another version or by hand.
  const result = {apps: Object.create(null)};
  let apps = false;
  for (const raw of String(contents).split(/\r?\n/)) {
    const line = raw.replace(/#.*$/, "").trim();
    if (!line) continue;
    if (line === "[apps]" && !apps) { apps = true; continue; }
    const match = apps
      ? line.match(/^"([A-Za-z0-9_.]+)"\s*=\s*"(auto|compatibility|preserve)"$/)
      : line.match(/^(version|default)\s*=\s*(1|"(?:auto|compatibility|preserve)")$/);
    if (!match) throw new Error("Unsupported auth-signing TOML; reload or edit the file directly");
    const target = apps ? result.apps : result;
    if (Object.hasOwn(target, match[1])) throw new Error("Duplicate auth-signing setting");
    target[match[1]] = apps ? match[2] : match[1] === "version" && match[2] === "1" ? 1 : match[2].replaceAll('"', "");
  }
  return ommegaAuthValidate(result);
}

function ommegaAuthToml(config) {
  ommegaAuthValidate(config);
  return ['# Ommega authentication-signing policy. New keys only.', 'version = 1',
    'default = "' + config.default + '"', '', '[apps]',
    ...Object.keys(config.apps).sort().map(pkg => '"' + pkg + '" = "' + config.apps[pkg] + '"'), ''].join("\n");
}

function ommegaAuthReadCommand() {
  return 'if [ ! -e "' + OMMEGA_AUTH_SIGNING + '" ]; then printf "M:"; ' +
    'elif [ -f "' + OMMEGA_AUTH_SIGNING + '" ]; then printf "F:"; base64 < "' + OMMEGA_AUTH_SIGNING + '"; else exit 1; fi';
}

async function ommegaAuthRead() {
  const response = await ommegaReadOnly(ommegaAuthReadCommand());
  if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not read auth-signing policy");
  const encoded = String(response.stdout).replace(/\s/g, "");
  if (encoded === "M:") return {contents: null, config: ommegaAuthParse(null)};
  if (!encoded.startsWith("F:")) throw new Error("Invalid policy read response");
  const bytes = Uint8Array.from(atob(encoded.slice(2)), c => c.charCodeAt(0));
  const contents = new TextDecoder("utf-8", {fatal: true, ignoreBOM: true}).decode(bytes);
  return {contents, config: ommegaAuthParse(contents)};
}

function ommegaAuthWriteCommand(original, config) {
  const payload = ommegaSoterRemoteBase64(JSON.stringify({expected: original, replacement: ommegaAuthToml(config)}));
  // This separate Rust executable only writes this policy. It cannot start a
  // daemon or issue HAL calls, even when launched from the manager root shell.
  return ["set -e",
    'ommega_auth_writer="/data/adb/modules/ommega/libs/arm64-v8a/ommega-auth-policy"',
    'if [ ! -x "$ommega_auth_writer" ]; then ommega_auth_writer="/data/adb/modules/ommega/libs/x86_64/ommega-auth-policy"; fi',
    '[ -x "$ommega_auth_writer" ] || { echo "Policy writer unavailable; install the complete A module" >&2; exit 1; }',
    "printf '%s' '" + payload + "' | base64 -d | \"$ommega_auth_writer\" write"].join("\n");
}

function ommegaAuthModeName(mode) {
  return ommegaUiLocalize({auto: "自动 / Auto", compatibility: "支付兼容 / Payment compatibility", preserve: "保持认证要求 / Preserve authentication"}[mode]);
}

function ommegaAuthStatus(message, apps = false) {
  const element = document.getElementById(apps ? "ommega-auth-app-status" : "ommega-auth-status");
  if (element) element.textContent = message;
  if (!apps && !ommegaAuthConfig) {
    const summary = document.getElementById("ommega-auth-summary");
    if (summary) summary.textContent = message;
  }
}

function ommegaAuthStrongboxMasked() {
  if (typeof ommegaCapabilityState === "undefined" || !ommegaCapabilityState) return false;
  return Boolean(
    (ommegaCapabilityState.config && ommegaCapabilityState.config.strongbox) ||
    (ommegaCapabilityState.mounted && ommegaCapabilityState.mounted.strongbox)
  );
}

function ommegaAuthStrongboxLabel(legacy = false) {
  if (ommegaAuthStrongboxMasked()) {
    return legacy
      ? ommegaUiLocalize("StrongBox 槽位 (屏蔽 StrongBox 已开启) / StrongBox keybox (Mask StrongBox enabled)")
      : ommegaUiLocalize("StrongBox 槽位 (屏蔽 StrongBox 已开启) / StrongBox slot (Mask StrongBox enabled)");
  }
  return legacy
    ? ommegaUiLocalize("StrongBox 槽位 / StrongBox keybox")
    : ommegaUiLocalize("StrongBox 槽位 / StrongBox slot");
}

function ommegaAuthSyncRowDisabled(row, disabled) {
  if (!row) return;
  if (row.classList && typeof row.classList.toggle === "function") row.classList.toggle("is-disabled", disabled);
  if (typeof row.setAttribute === "function") row.setAttribute("aria-disabled", String(disabled));
}

async function ommegaAuthWriteKeyboxSource(value) {
  const normalized = value === "strongbox" && !ommegaAuthStrongboxMasked() ? "strongbox" : "tee";
  const response = await _("set -e; d=$(dirname '" + OMMEGA_AUTH_KEYBOX_CONF + "'); mkdir -p \"$d\"; printf 'source=" + normalized + "\\n' > '" + OMMEGA_AUTH_KEYBOX_CONF + ".tmp'; chown keystore:keystore '" + OMMEGA_AUTH_KEYBOX_CONF + ".tmp'; chmod 600 '" + OMMEGA_AUTH_KEYBOX_CONF + ".tmp'; mv -f '" + OMMEGA_AUTH_KEYBOX_CONF + ".tmp' '" + OMMEGA_AUTH_KEYBOX_CONF + "'");
  if (response && response.errno !== undefined && Number(response.errno) !== 0) {
    throw new Error(response.stderr || "Could not save keybox source");
  }
  return normalized;
}

async function ommegaAuthDegradeKeyboxIfMasked() {
  if (!ommegaAuthStrongboxMasked() || ommegaAuthKeyboxSource !== "strongbox") return false;
  ommegaAuthKeyboxSource = "tee";
  try {
    await ommegaAuthWriteKeyboxSource("tee");
  } catch {
    // The TA also enforces TEE fallback whenever StrongBox masking is active.
  }
  return true;
}

function ommegaAuthSyncKeyboxDialog() {
  const dialog = document.getElementById("om-keybox-source-dialog");
  if (!dialog || typeof dialog.querySelectorAll !== "function") return;
  const masked = ommegaAuthStrongboxMasked();
  const value = masked ? "tee" : (ommegaAuthKeyboxSource || "tee");
  let strongboxRadio = null;
  for (const radio of dialog.querySelectorAll('input[name="om-keybox-source"]')) {
    radio.checked = radio.value === value;
    if (radio.value === "strongbox") {
      radio.disabled = masked;
      strongboxRadio = radio;
    }
  }
  const strongboxRow = document.getElementById("om-keybox-source-strongbox-row") ||
    (strongboxRadio && typeof strongboxRadio.closest === "function" ? strongboxRadio.closest("label") : null);
  ommegaAuthSyncRowDisabled(strongboxRow, masked);
  const strongboxLabel = document.getElementById("om-keybox-source-strongbox-label");
  if (strongboxLabel) strongboxLabel.textContent = ommegaAuthStrongboxLabel(false);
  const status = document.getElementById("om-keybox-source-status");
  if (status) {
    status.textContent = masked
      ? ommegaUiLocalize("当前：TEE 槽位（屏蔽 StrongBox 已开启，已自动退化为 TEE） / Current: TEE slot (Mask StrongBox enabled; degraded to TEE)")
      : value === "strongbox"
        ? ommegaUiLocalize("当前：StrongBox 槽位 / Current: StrongBox slot")
        : ommegaUiLocalize("当前：TEE 槽位 / Current: TEE slot");
  }
}

async function ommegaAuthOnCapabilityChange() {
  await ommegaAuthDegradeKeyboxIfMasked();
  ommegaAuthSync();
  ommegaAuthSyncKeyboxDialog();
}

function ommegaAuthSync() {
  const policy = document.getElementById("ommega-auth-policy-dialog");
  if (policy?.querySelectorAll) {
    for (const control of policy.querySelectorAll("input,button")) {
      control.disabled = ommegaAuthBusy || (!ommegaAuthConfig && control.id !== "ommega-auth-reload");
      if (control.id === "ommega-auth-policy-back") control.disabled = false;
    }
    const strongboxMasked = ommegaAuthStrongboxMasked();
    const effectiveKeybox = strongboxMasked ? "tee" : (ommegaAuthKeyboxSource || "tee");
    for (const radio of policy.querySelectorAll('input[name="ommega-auth-mode"]')) radio.checked = radio.value === ommegaAuthDraft;
    for (const radio of policy.querySelectorAll('input[name="ommega-auth-keybox"]')) {
      radio.checked = radio.value === effectiveKeybox;
      if (radio.value === "strongbox" && strongboxMasked) radio.disabled = true;
    }
    ommegaAuthSyncRowDisabled(document.getElementById("ommega-auth-keybox-strongbox-row"), strongboxMasked);
    const strongboxLabel = document.getElementById("ommega-auth-keybox-strongbox-label");
    if (strongboxLabel) strongboxLabel.textContent = ommegaAuthStrongboxLabel(true);
  }
  const count = Object.keys(ommegaAuthConfig?.apps || {}).length;
  const button = document.getElementById("ommega-auth-apps");
  if (button) {
    button.disabled = ommegaAuthBusy || !ommegaAuthConfig;
    button.textContent = ommegaUiLocalize("单应用例外 / App exceptions") + " (" + count + ")";
  }
  const launcher = document.getElementById("ommega-auth-open");
  if (launcher) launcher.disabled = ommegaAuthBusy;
  const summary = document.getElementById("ommega-auth-summary");
  if (summary && ommegaAuthConfig) summary.textContent = ommegaAuthModeName(ommegaAuthConfig.default) + " · " +
    ommegaUiLocalize("单应用例外 / App exceptions") + " " + count;
  const dialog = document.getElementById("ommega-auth-dialog");
  if (dialog?.querySelectorAll) for (const control of dialog.querySelectorAll("button,input,select")) {
    control.disabled = ommegaAuthBusy;
    if (["ommega-auth-app-save", "ommega-auth-search", "ommega-auth-system"].includes(control.id)) control.disabled ||= !ommegaAuthAppsLoaded;
    if (control.id === "ommega-auth-app-back") control.disabled = false;
  }
}

async function ommegaAuthRefresh() {
  void ommegaAuthReadKeyboxSource();
  if (ommegaAuthBusy) return;
  ommegaAuthBusy = true; ommegaAuthSync();
  ommegaAuthStatus(ommegaUiLocalize("正在读取… / Loading…"));
  try {
    const read = await ommegaAuthRead();
    ommegaAuthConfig = read.config; ommegaAuthOriginal = read.contents;
    ommegaAuthDraft = read.config.default;
    ommegaAuthStatus(ommegaUiLocalize("当前策略 / Current policy") + ": " + ommegaAuthModeName(read.config.default));
  } catch (error) {
    ommegaAuthConfig = null;
    ommegaAuthStatus(ommegaUiLocalize("读取失败 / Could not read policy") + ": " + error.message);
  } finally { ommegaAuthBusy = false; ommegaAuthSync(); }
}

async function ommegaAuthCommit(original, config) {
  const response = await _(ommegaAuthWriteCommand(original, config));
  if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not write policy");
  const read = await ommegaAuthRead();
  if (ommegaAuthToml(read.config) !== ommegaAuthToml(config)) throw new Error("Policy readback did not match");
  ommegaAuthConfig = read.config; ommegaAuthOriginal = read.contents;
}

async function ommegaAuthReadKeyboxSource() {
  try {
    const response = await ommegaReadOnly("cat '" + OMMEGA_AUTH_KEYBOX_CONF + "' 2>/dev/null");
    const text = String((response && response.stdout) || "");
    ommegaAuthKeyboxSource = /source\s*=\s*strongbox/i.test(text) ? "strongbox" : "tee";
  } catch {
    ommegaAuthKeyboxSource = "tee";
  }
  await ommegaAuthDegradeKeyboxIfMasked();
  ommegaAuthSync();
  ommegaAuthSyncKeyboxDialog();
}

async function ommegaAuthOpenPolicy() {
  const dialog = document.getElementById("ommega-auth-policy-dialog");
  if (dialog.open || ommegaAuthBusy) return;
  dialog.showModal();
  await ommegaAuthRefresh();
  if (dialog.open) (dialog.querySelector("input:checked") || document.getElementById("ommega-auth-reload")).focus();
}

async function ommegaAuthSaveDefault() {
  if (ommegaAuthBusy || !ommegaAuthConfig) return;
  ommegaAuthBusy = true; ommegaAuthSync();
  ommegaAuthStatus(ommegaUiLocalize("正在保存… / Saving…"));
  try {
    await ommegaAuthCommit(ommegaAuthOriginal, {...ommegaAuthConfig, default: ommegaAuthDraft});
    ommegaAuthStatus(ommegaUiLocalize("策略已保存，将用于之后新建的密钥。 / Policy saved for newly created keys."));
    document.getElementById("ommega-auth-policy-dialog")?.close();
  } catch (error) {
    ommegaAuthStatus(ommegaUiLocalize("保存失败 / Could not save policy") + ": " + error.message);
  } finally {
    ommegaAuthBusy = false; ommegaAuthSync();
    const policy = document.getElementById("ommega-auth-policy-dialog");
    if (policy && !policy.open) document.getElementById("ommega-auth-open")?.focus();
  }
}

function ommegaAuthFilteredApps(query) {
  const search = String(query).trim().toLocaleLowerCase();
  return ommegaAuthInventory.filter(app => (ommegaAuthShowSystem || !app.system) &&
    (app.appName + " " + app.packageName).toLocaleLowerCase().includes(search));
}

function ommegaAuthLoadIcon(image, packageName) {
  // Both settings lists share the actual app icon pipeline. A failed manager
  // scheme may still have a PackageManager drawable available.
  let schemeTried = false, drawableTried = false;
  const source = value => {
    image.hidden = false; image.style.opacity = "0";
    if (image.previousElementSibling) image.previousElementSibling.hidden = false;
    image.src = value;
  };
  const next = () => {
    if (!schemeTried && typeof globalThis.ksu?.exec === "function") {
      schemeTried = true; source("ksu://icon/" + packageName); return;
    }
    if (!drawableTried && typeof $packageManager !== "undefined" && typeof ks === "function") {
      drawableTried = true;
      Promise.resolve().then(() => ks($packageManager.getApplicationIcon(packageName, 0, 0)))
        .then(response => response.arrayBuffer()).then(buffer => {
          const value = "data:image/png;base64," + Ts(buffer);
          if (typeof dr !== "undefined") dr.set(packageName, value);
          source(value);
        }).catch(next);
      return;
    }
    image.hidden = true;
    if (image.previousElementSibling) image.previousElementSibling.hidden = false;
  };
  image.addEventListener("load", () => {
    image.hidden = false; image.style.opacity = "1";
    if (image.previousElementSibling) image.previousElementSibling.hidden = true;
  });
  image.addEventListener("error", next);
  if (typeof dr !== "undefined" && dr.has(packageName)) source(dr.get(packageName));
  else next();
}

function ommegaAuthRenderApps() {
  const list = document.getElementById("ommega-auth-app-list");
  const matches = ommegaAuthFilteredApps(document.getElementById("ommega-auth-search").value);
  list.replaceChildren();
  for (const app of matches.slice(0, ommegaAuthLimit)) {
    const row = document.createElement("div"); row.className = "ommega-auth-app";
    const picture = document.createElement("span"); picture.className = "ommega-auth-icon"; picture.setAttribute("aria-hidden", "true");
    const fallback = document.createElement("span"); fallback.textContent = [...app.appName][0] || "A";
    const image = document.createElement("img"); image.alt = ""; image.width = 40; image.height = 40;
    image.loading = "lazy"; image.decoding = "async";
    picture.append(fallback, image); ommegaAuthLoadIcon(image, app.packageName);
    const name = document.createElement("span"); name.className = "ommega-auth-app-name";
    const title = document.createElement("strong"); title.textContent = app.appName;
    const pkg = document.createElement("small"); pkg.textContent = app.packageName; name.append(title, pkg);
    const select = document.createElement("select");
    select.setAttribute("aria-label", app.appName + " — " + app.packageName);
    for (const mode of ["inherit", ...OMMEGA_AUTH_MODES]) {
      const option = document.createElement("option"); option.value = mode;
      option.textContent = mode === "inherit"
        ? ommegaUiLocalize("使用默认 / Use default") + " (" + ommegaAuthModeName(ommegaAuthConfig.default) + ")"
        : ommegaAuthModeName(mode);
      select.appendChild(option);
    }
    select.value = ommegaAuthAppsDraft[app.packageName] || "inherit";
    select.addEventListener("change", () => {
      if (select.value === "inherit") delete ommegaAuthAppsDraft[app.packageName];
      else ommegaAuthAppsDraft[app.packageName] = select.value;
      ommegaAuthStatus(ommegaUiLocalize("例外尚未保存 / Exceptions not saved yet"), true);
    });
    row.append(picture, name, select); list.appendChild(row);
  }
  const more = document.getElementById("ommega-auth-more");
  more.hidden = matches.length <= ommegaAuthLimit;
  ommegaAuthStatus(ommegaUiLocalize("匹配应用 / Matching apps") + ": " + matches.length, true);
}

async function ommegaAuthReadApps(type) {
  const packages = [...new Set(await Zo(type))].filter(ommegaAuthPackage);
  return (await ommegaNames(packages, {})).map(app => ({...app, system: type === "system"}));
}

async function ommegaAuthOpenApps() {
  if (ommegaAuthBusy || !ommegaAuthConfig) return;
  const session = ++ommegaAuthAppSession;
  ommegaAuthAppsDraft = {...ommegaAuthConfig.apps}; ommegaAuthAppsOriginal = ommegaAuthOriginal;
  ommegaAuthInventory = []; ommegaAuthShowSystem = false; ommegaAuthSystemsLoaded = false;
  ommegaAuthLoadingApps = true; ommegaAuthAppsLoaded = false;
  const dialog = document.getElementById("ommega-auth-dialog");
  document.getElementById("ommega-auth-system").checked = false;
  document.getElementById("ommega-auth-search").value = "";
  document.getElementById("ommega-auth-app-list").replaceChildren();
  document.getElementById("ommega-auth-more").hidden = true;
  dialog.showModal(); ommegaAuthSync();
  ommegaAuthStatus(ommegaUiLocalize("正在读取用户应用… / Loading user apps…"), true);
  try {
    const apps = await ommegaAuthReadApps("user");
    if (session !== ommegaAuthAppSession || !dialog.open) return;
    ommegaAuthInventory = apps;
    ommegaAuthInventory.sort((a, b) => a.appName.localeCompare(b.appName));
    ommegaAuthAppsLoaded = true; ommegaAuthLimit = 40; ommegaAuthRenderApps();
  } catch (error) {
    if (session === ommegaAuthAppSession && dialog.open) ommegaAuthStatus(ommegaUiLocalize("读取应用失败，请返回后重试 / Could not load apps; go back and retry") + ": " + error.message, true);
  } finally {
    if (session === ommegaAuthAppSession) { ommegaAuthLoadingApps = false; ommegaAuthSync(); }
  }
}

async function ommegaAuthToggleSystem() {
  ommegaAuthShowSystem = document.getElementById("ommega-auth-system").checked;
  ommegaAuthLimit = 40;
  if (!ommegaAuthShowSystem || ommegaAuthSystemsLoaded) { ommegaAuthRenderApps(); return; }
  if (ommegaAuthLoadingApps) return;
  const session = ommegaAuthAppSession;
  ommegaAuthLoadingApps = true;
  ommegaAuthStatus(ommegaUiLocalize("正在读取系统应用… / Loading system apps…"), true);
  try {
    const apps = await ommegaAuthReadApps("system");
    if (session !== ommegaAuthAppSession) return;
    const byPackage = new Map(ommegaAuthInventory.map(app => [app.packageName, app]));
    for (const app of apps) if (!byPackage.has(app.packageName)) byPackage.set(app.packageName, app);
    ommegaAuthInventory = [...byPackage.values()].sort((a, b) => a.appName.localeCompare(b.appName));
    ommegaAuthSystemsLoaded = true; ommegaAuthRenderApps();
  } catch (error) {
    if (session === ommegaAuthAppSession) {
      ommegaAuthShowSystem = false; document.getElementById("ommega-auth-system").checked = false;
      ommegaAuthStatus(ommegaUiLocalize("读取系统应用失败 / Could not load system apps") + ": " + error.message, true);
    }
  } finally {
    if (session === ommegaAuthAppSession) { ommegaAuthLoadingApps = false; ommegaAuthSync(); }
  }
}

async function ommegaAuthSaveApps() {
  if (ommegaAuthBusy || !ommegaAuthAppsDraft || !ommegaAuthAppsLoaded) return;
  ommegaAuthBusy = true; ommegaAuthSync();
  ommegaAuthStatus(ommegaUiLocalize("正在保存… / Saving…"), true);
  try {
    await ommegaAuthCommit(ommegaAuthAppsOriginal, {...ommegaAuthConfig, apps: ommegaAuthAppsDraft});
    document.getElementById("ommega-auth-dialog").close();
    ommegaAuthStatus(ommegaUiLocalize("单应用例外已保存，将用于之后新建的密钥。 / App exceptions saved for newly created keys."));
  } catch (error) {
    ommegaAuthStatus(ommegaUiLocalize("保存失败 / Could not save policy") + ": " + error.message, true);
  } finally {
    ommegaAuthBusy = false; ommegaAuthSync();
    if (document.getElementById("ommega-auth-policy-dialog").open && !document.getElementById("ommega-auth-dialog").open) document.getElementById("ommega-auth-apps").focus();
  }
}

function ommegaInstallAuthSigning() {
  const slot = document.getElementById("om-auth-signing-slot");
  if (!slot || typeof slot.appendChild !== "function" || document.getElementById("ommega-auth-signing")) return false;
  const panel = document.createElement("section"); panel.id = "ommega-auth-signing";
  const back = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m14 5-7 7 7 7"/></svg>';
  const forward = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m9 5 7 7-7 7"/></svg>';
  panel.innerHTML = ommegaUiLocalizeHtml(
    '<button type="button" id="ommega-auth-open" class="om-action"><span>认证签名策略 / Authentication signing<small id="ommega-auth-summary">正在读取… / Loading…</small></span>' + forward + '</button>' +
    '<dialog id="ommega-auth-policy-dialog" class="ommega-auth-modal" aria-labelledby="ommega-auth-heading" data-om-return-focus="ommega-auth-open">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-auth-policy-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-auth-heading">认证签名策略 / Authentication signing</h2></header>' +
    '<div class="ommega-auth-policy-content"><fieldset aria-labelledby="ommega-auth-heading">' +
    '<label><input type="radio" name="ommega-auth-mode" value="auto"><span><strong>自动（推荐） / Auto (recommended)</strong><small>识别已知认证检测探针，其余请求优先支付兼容。 / Preserve known authentication probes; use payment compatibility for other eligible requests.</small></span></label>' +
    '<label><input type="radio" name="ommega-auth-mode" value="compatibility"><span><strong>支付兼容 / Payment compatibility</strong><small>在 A 端验证认证并签名，使用本地 keybox 签发证书。 / Authenticate and sign on A; issue the certificate with its local keybox.</small></span></label>' +
    '<label><input type="radio" name="ommega-auth-mode" value="preserve"><span><strong>保持认证要求 / Preserve authentication</strong><small>在 B 端保留认证要求并签名，部分应用的指纹签名可能失败。 / Keep the authentication requirements and sign on B; fingerprint signing may fail in some apps.</small></span></label>' +
    '</fieldset><fieldset aria-labelledby="ommega-auth-heading"><legend>指纹签名证书的签发 keybox / Issuer keybox for locally signed fingerprint keys</legend>' +
    '<label><input type="radio" name="ommega-auth-keybox" value="tee"><span><strong>TEE 槽位 / TEE keybox</strong><small>使用 keybox.xml / Uses keybox.xml</small></span></label>' +
    '<label id="ommega-auth-keybox-strongbox-row"><input type="radio" name="ommega-auth-keybox" value="strongbox"><span><strong id="ommega-auth-keybox-strongbox-label">StrongBox 槽位 / StrongBox keybox</strong><small>使用 keybox-strongbox.xml，缺失时回退 TEE / Uses keybox-strongbox.xml, falls back to TEE</small></span></label>' +
    '</fieldset><p class="ommega-auth-note">仅影响之后新建的密钥，已有密钥不会自动转换。 / Only affects newly created keys. Existing keys are not converted.</p>' +
    '<button type="button" id="ommega-auth-apps" class="om-action">单应用例外 / App exceptions</button>' +
    '<div id="ommega-auth-status" role="status" aria-live="polite"></div>' +
    '<div class="ommega-auth-actions"><button type="button" id="ommega-auth-reload" class="om-button secondary">重新读取 / Reload</button><button type="button" id="ommega-auth-save" class="om-button">保存策略 / Save policy</button></div></div></dialog>' +
    '<dialog id="ommega-auth-dialog" class="ommega-auth-modal" aria-labelledby="ommega-auth-app-heading" data-om-return-focus="ommega-auth-apps">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-auth-app-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-auth-app-heading">单应用例外 / App exceptions</h2><button type="button" id="ommega-auth-app-save" class="om-button">保存 / Save</button></header>' +
    '<div class="ommega-auth-app-filters"><label for="ommega-auth-search">搜索应用名称或包名 / Search app name or package</label><input id="ommega-auth-search" type="search" autocomplete="off">' +
    '<label class="ommega-auth-system-option"><input id="ommega-auth-system" type="checkbox" role="switch"><span>显示系统应用 / Show system apps</span></label>' +
    '<small>例外仅对作用域内应用生效；全局作用域下仍然有效。 / Exceptions apply only to apps in scope and remain active in global scope.</small>' +
    '<div id="ommega-auth-app-status" role="status" aria-live="polite"></div></div>' +
    '<div id="ommega-auth-app-list"></div><button type="button" id="ommega-auth-more" class="om-button secondary" hidden>显示更多 / Show more</button></dialog>');
  slot.appendChild(panel);
  const byId = id => document.getElementById(id);
  byId("ommega-auth-open").addEventListener("click", ommegaAuthOpenPolicy);
  byId("ommega-auth-save").addEventListener("click", ommegaAuthSaveDefault);
  byId("ommega-auth-reload").addEventListener("click", ommegaAuthRefresh);
  byId("ommega-auth-apps").addEventListener("click", ommegaAuthOpenApps);
  byId("ommega-auth-app-save").addEventListener("click", ommegaAuthSaveApps);
  byId("ommega-auth-policy-back").addEventListener("click", () => byId("ommega-auth-policy-dialog").close());
  byId("ommega-auth-app-back").addEventListener("click", () => byId("ommega-auth-dialog").close());
  byId("ommega-auth-policy-dialog").addEventListener("close", () => byId("ommega-auth-open").focus());
  byId("ommega-auth-dialog").addEventListener("close", () => {
    ++ommegaAuthAppSession; ommegaAuthLoadingApps = false;
    if (byId("ommega-auth-policy-dialog").open) byId("ommega-auth-apps").focus();
  });
  byId("ommega-auth-search").addEventListener("input", () => { ommegaAuthLimit = 40; ommegaAuthRenderApps(); });
  byId("ommega-auth-system").addEventListener("change", ommegaAuthToggleSystem);
  byId("ommega-auth-more").addEventListener("click", () => { ommegaAuthLimit += 40; ommegaAuthRenderApps(); });
  for (const radio of panel.querySelectorAll('input[name="ommega-auth-keybox"]')) radio.addEventListener("change", async () => {
    if (radio.value === "strongbox" && ommegaAuthStrongboxMasked()) {
      ommegaAuthKeyboxSource = "tee";
      ommegaAuthSync();
      ommegaAuthSyncKeyboxDialog();
      return;
    }
    try {
      ommegaAuthKeyboxSource = await ommegaAuthWriteKeyboxSource(radio.value);
      ommegaAuthSync();
      ommegaAuthSyncKeyboxDialog();
      ommegaAuthStatus(ommegaUiLocalize("签发 keybox 已切换 / Issuer keybox updated"));
    } catch (error) {
      ommegaAuthSync();
      ommegaAuthSyncKeyboxDialog();
      ommegaAuthStatus(ommegaUiLocalize("保存失败 / Save failed") + ": " + String(error).slice(0, 80));
    }
  });
  for (const radio of panel.querySelectorAll('input[name="ommega-auth-mode"]')) radio.addEventListener("change", () => {
    ommegaAuthDraft = radio.value;
    ommegaAuthStatus(ommegaUiLocalize("策略尚未保存 / Policy not saved yet"));
  });
  ommegaAuthRefresh(); return true;
}

ommegaInstallAuthSigning();
if (typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaInstallAuthSigning);


// Fingerprint signing keybox choice: a persistent Settings entry, because the
// application-policy launchers are hidden once per-app pages take over.
function ommegaAuthInstallKeyboxDialog() {
  const open = document.getElementById("om-keybox-source-open");
  const dialog = document.getElementById("om-keybox-source-dialog");
  const close = document.getElementById("om-keybox-source-close");
  const status = document.getElementById("om-keybox-source-status");
  if (!open || !dialog) return;
  if (open.dataset && open.dataset.bound) return;
  if (open.dataset) open.dataset.bound = "1";
  const read = async () => {
    try {
      const response = await ommegaReadOnly("cat '" + OMMEGA_AUTH_KEYBOX_CONF + "' 2>/dev/null");
      return /source\s*=\s*strongbox/i.test(String((response && response.stdout) || "")) ? "strongbox" : "tee";
    } catch {
      return "tee";
    }
  };
  open.addEventListener("click", async () => {
    ommegaAuthKeyboxSource = await read();
    if ((typeof ommegaCapabilityState === "undefined" || !ommegaCapabilityState) &&
        typeof ommegaCapabilityRead === "function") {
      try {
        ommegaCapabilityState = await ommegaCapabilityRead();
      } catch {
        // Keep the last known capability state when the status binary is unavailable.
      }
    }
    await ommegaAuthDegradeKeyboxIfMasked();
    ommegaAuthSyncKeyboxDialog();
    ommegaAuthSync();
    if (typeof dialog.showModal === "function") dialog.showModal();
  });
  if (close) close.addEventListener("click", () => dialog.close());
  for (const radio of dialog.querySelectorAll('input[name="om-keybox-source"]')) {
    radio.addEventListener("change", async () => {
      if (radio.value === "strongbox" && ommegaAuthStrongboxMasked()) {
        ommegaAuthKeyboxSource = "tee";
        ommegaAuthSyncKeyboxDialog();
        ommegaAuthSync();
        return;
      }
      try {
        ommegaAuthKeyboxSource = await ommegaAuthWriteKeyboxSource(radio.value);
        ommegaAuthSyncKeyboxDialog();
        ommegaAuthSync();
      } catch (error) {
        ommegaAuthSyncKeyboxDialog();
        ommegaAuthSync();
        if (status) status.textContent = ommegaUiLocalize("保存失败 / Save failed") + ": " + String(error).slice(0, 80);
      }
    });
  }
  ommegaAuthSyncKeyboxDialog();
}

try {
  ommegaAuthInstallKeyboxDialog();
} catch {
  // The shell may not be mounted yet; the event below retries.
}
if (typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaAuthInstallKeyboxDialog);

// Independent application scope for the bundled exp6 property view.
let ommegaCpuState = null, ommegaCpuDraft = null, ommegaCpuAppsDraft = null;
let ommegaCpuBusy = false, ommegaCpuLoadingApps = false;
let ommegaCpuSession = 0, ommegaCpuAppSession = 0;
let ommegaCpuInventory = [], ommegaCpuLimit = 40, ommegaCpuSystemsLoaded = false;

function ommegaCpuValidate(config) {
  if (!config || typeof config.enabled !== "boolean" || !Array.isArray(config.packages) ||
      config.packages.length > 4096 || new Set(config.packages).size !== config.packages.length ||
      config.packages.some(pkg => !ommegaAuthPackage(pkg))) throw new Error("Invalid CPU scope");
  return config;
}

function ommegaCpuText(config) {
  ommegaCpuValidate(config);
  return "version=1\nenabled=" + config.enabled + "\n" +
    [...config.packages].sort().map(pkg => "package=" + pkg + "\n").join("");
}

function ommegaCpuCommand(command, payload = null) {
  if (!["status", "write"].includes(command)) throw new Error("Unsupported CPU policy command");
  const prefix = ['set -e',
    'ommega_cpu_writer="/data/adb/modules/ommega/libs/arm64-v8a/ommega-cpu-policy"',
    'if [ ! -x "$ommega_cpu_writer" ]; then ommega_cpu_writer="/data/adb/modules/ommega/libs/x86_64/ommega-cpu-policy"; fi',
    '[ -x "$ommega_cpu_writer" ] || { echo "CPU policy writer unavailable; install the complete A module" >&2; exit 1; }'];
  prefix.push(payload === null ? '"$ommega_cpu_writer" status' :
    "printf '%s' '" + ommegaSoterRemoteBase64(JSON.stringify(payload)) + "' | base64 -d | \"$ommega_cpu_writer\" write");
  return prefix.join("\n");
}

async function ommegaCpuRead() {
  const response = await ommegaReadOnly(ommegaCpuCommand("status"));
  if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not read CPU scope");
  const state = JSON.parse(response.stdout);
  ommegaCpuValidate(state.config);
  if (state.original !== null && typeof state.original !== "string") throw new Error("Invalid CPU policy response");
  if (state.engine !== "exp6" || typeof state.standalone_active !== "boolean") throw new Error("Incompatible CPU module");
  return state;
}

function ommegaCpuStatus(message, apps = false) {
  const element = document.getElementById(apps ? "ommega-cpu-app-status" : "ommega-cpu-status");
  if (element) element.textContent = message;
}

function ommegaCpuSync() {
  const get = id => document.getElementById(id);
  const policy = get("ommega-cpu-policy-dialog");
  if (!policy) return;
  for (const control of policy.querySelectorAll("button,input"))
    control.disabled = control.id !== "ommega-cpu-policy-back" && (ommegaCpuBusy || !ommegaCpuDraft && control.id !== "ommega-cpu-reload");
  if (ommegaCpuDraft) get("ommega-cpu-enabled").checked = ommegaCpuDraft.enabled;
  const profile = ommegaCpuState?.profile?.properties;
  const profileReady = profile && ["ro.product.brand", "ro.product.device", "ro.product.name", "ro.product.manufacturer", "ro.product.model", "ro.soc.model"]
    .every(key => typeof profile[key] === "string" && profile[key]);
  get("ommega-cpu-save").disabled = ommegaCpuBusy || !ommegaCpuDraft ||
    ommegaCpuDraft.enabled && (!profileReady || ommegaCpuState?.standalone_active);
  get("ommega-cpu-scope-count").textContent = ommegaUiLocalize("已选应用 / Selected apps") + ": " + (ommegaCpuDraft?.packages.length || 0);
  for (const [id, key] of [["model", "ro.product.model"], ["soc", "ro.soc.model"], ["brand", "ro.product.brand"],
    ["device", "ro.product.device"], ["product", "ro.product.name"], ["manufacturer", "ro.product.manufacturer"]])
    get("ommega-cpu-b-" + id).textContent = profile?.[key] || "—";
  get("ommega-cpu-profile-note").textContent = ommegaUiLocalize(ommegaCpuState?.standalone_active
    ? "独立 MaskCPU 仍已启用。请先停用独立模块，并在 A 重启后使用此入口。 / Standalone MaskCPU is active. Disable it and restart A before using this entry."
    : profileReady ? "属性由 B 端自动提供。 / Properties are supplied automatically by B."
      : "尚未收到 B 端属性。请安装配套 B 模块并连接远程链路。 / No B properties received. Install the matching B module and connect the relay.");
  const summary = get("ommega-cpu-summary");
  if (ommegaCpuState) summary.textContent = ommegaUiLocalize(ommegaCpuState.config.enabled ? "已启用 / Enabled" : "已关闭 / Off") +
    " · " + ommegaCpuState.config.packages.length + " " + ommegaUiLocalize("个应用 / apps");
  for (const control of get("ommega-cpu-app-dialog").querySelectorAll("button,input"))
    control.disabled = control.id !== "ommega-cpu-app-back" && (ommegaCpuLoadingApps || ommegaCpuBusy);
}

async function ommegaCpuRefresh() {
  if (ommegaCpuBusy) return;
  const session = ++ommegaCpuSession;
  ommegaCpuBusy = true; ommegaCpuSync();
  ommegaCpuStatus(ommegaUiLocalize("正在读取… / Loading…"));
  try {
    const state = await ommegaCpuRead();
    if (session !== ommegaCpuSession) return;
    ommegaCpuState = state;
    ommegaCpuDraft = {enabled:state.config.enabled, packages:[...state.config.packages]};
    ommegaCpuStatus("");
  } catch (error) {
    if (session === ommegaCpuSession) {
      ommegaCpuState = null; ommegaCpuDraft = null;
      ommegaCpuStatus(ommegaUiLocalize("读取失败 / Could not load settings") + ": " + error.message);
      document.getElementById("ommega-cpu-summary").textContent = ommegaUiLocalize("状态不可用 / Status unavailable");
    }
  } finally { ommegaCpuBusy = false; ommegaCpuSync(); }
}

async function ommegaCpuOpenPolicy() {
  const dialog = document.getElementById("ommega-cpu-policy-dialog");
  if (dialog.open) return;
  dialog.showModal();
  await ommegaCpuRefresh();
}

async function ommegaCpuSave() {
  if (ommegaCpuBusy || !ommegaCpuDraft || !ommegaCpuState) return;
  const config = {enabled:ommegaCpuDraft.enabled, packages:[...ommegaCpuDraft.packages]};
  if (config.enabled && (!ommegaCpuState.profile || ommegaCpuState.standalone_active)) return;
  ommegaCpuBusy = true; ommegaCpuSync();
  ommegaCpuStatus(ommegaUiLocalize("正在保存… / Saving…"));
  try {
    const response = await _(ommegaCpuCommand("write", {expected:ommegaCpuState.original, replacement:ommegaCpuText(config)}));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not save CPU scope");
    const state = await ommegaCpuRead();
    if (ommegaCpuText(state.config) !== ommegaCpuText(config)) throw new Error("CPU scope readback did not match");
    ommegaCpuState = state; ommegaCpuDraft = {...state.config, packages:[...state.config.packages]};
    document.getElementById("ommega-cpu-policy-dialog").close();
  } catch (error) { ommegaCpuStatus(ommegaUiLocalize("保存失败 / Could not save settings") + ": " + error.message); }
  finally { ommegaCpuBusy = false; ommegaCpuSync(); }
}

function ommegaCpuRenderApps() {
  const get = id => document.getElementById(id);
  if (!ommegaCpuAppsDraft) return;
  const query = get("ommega-cpu-search").value.trim().toLocaleLowerCase();
  const system = get("ommega-cpu-system").checked;
  const matches = ommegaCpuInventory.filter(app => (system || !app.system) &&
    (app.appName + " " + app.packageName).toLocaleLowerCase().includes(query));
  const list = get("ommega-cpu-app-list"); list.replaceChildren();
  for (const app of matches.slice(0, ommegaCpuLimit)) {
    const row = document.createElement("label"); row.className = "ommega-auth-app";
    const picture = document.createElement("span"); picture.className = "ommega-auth-icon"; picture.setAttribute("aria-hidden", "true");
    const fallback = document.createElement("span"); fallback.textContent = [...app.appName][0] || "A";
    const image = document.createElement("img"); image.alt = ""; image.width = 40; image.height = 40; image.loading = "lazy"; image.decoding = "async";
    picture.append(fallback, image); ommegaAuthLoadIcon(image, app.packageName);
    const name = document.createElement("span"); name.className = "ommega-auth-app-name";
    const title = document.createElement("strong"); title.textContent = app.appName;
    const pkg = document.createElement("small"); pkg.textContent = app.packageName; name.append(title, pkg);
    const check = document.createElement("input"); check.type = "checkbox"; check.checked = ommegaCpuAppsDraft.has(app.packageName);
    check.setAttribute("aria-label", app.appName + " — " + app.packageName);
    check.addEventListener("change", () => {
      if (check.checked) ommegaCpuAppsDraft.add(app.packageName); else ommegaCpuAppsDraft.delete(app.packageName);
      ommegaCpuStatus(ommegaUiLocalize("已选应用 / Selected apps") + ": " + ommegaCpuAppsDraft.size, true);
    });
    row.append(picture, name, check); list.appendChild(row);
  }
  get("ommega-cpu-more").hidden = matches.length <= ommegaCpuLimit;
  ommegaCpuStatus(ommegaUiLocalize("匹配应用 / Matching apps") + ": " + matches.length + " · " +
    ommegaUiLocalize("已选 / Selected") + ": " + ommegaCpuAppsDraft.size, true);
}

async function ommegaCpuOpenApps() {
  if (ommegaCpuBusy || !ommegaCpuDraft) return;
  const session = ++ommegaCpuAppSession;
  ommegaCpuAppsDraft = new Set(ommegaCpuDraft.packages);
  ommegaCpuInventory = []; ommegaCpuLimit = 40; ommegaCpuSystemsLoaded = false;
  ommegaCpuLoadingApps = true;
  const get = id => document.getElementById(id), dialog = get("ommega-cpu-app-dialog");
  get("ommega-cpu-search").value = ""; get("ommega-cpu-system").checked = false;
  get("ommega-cpu-app-list").replaceChildren(); get("ommega-cpu-more").hidden = true;
  dialog.showModal(); ommegaCpuSync();
  ommegaCpuStatus(ommegaUiLocalize("正在读取用户应用… / Loading user apps…"), true);
  try {
    const apps = await ommegaAuthReadApps("user");
    if (session !== ommegaCpuAppSession || !dialog.open) return;
    const byPackage = new Map(apps.map(app => [app.packageName, app]));
    for (const pkg of ommegaCpuAppsDraft) if (!byPackage.has(pkg)) byPackage.set(pkg, {packageName:pkg, appName:pkg, system:false});
    ommegaCpuInventory = [...byPackage.values()].sort((a,b) => a.appName.localeCompare(b.appName));
    ommegaCpuRenderApps();
  } catch (error) {
    if (session === ommegaCpuAppSession) ommegaCpuStatus(ommegaUiLocalize("读取应用失败，请返回重试 / Could not load apps; go back and retry") + ": " + error.message, true);
  } finally {
    if (session === ommegaCpuAppSession) { ommegaCpuLoadingApps = false; ommegaCpuSync(); }
  }
}

async function ommegaCpuToggleSystem() {
  const get = id => document.getElementById(id);
  ommegaCpuLimit = 40;
  if (!get("ommega-cpu-system").checked || ommegaCpuSystemsLoaded) { ommegaCpuRenderApps(); return; }
  if (ommegaCpuLoadingApps) return;
  const session = ommegaCpuAppSession;
  ommegaCpuLoadingApps = true; ommegaCpuSync();
  try {
    const apps = await ommegaAuthReadApps("system");
    if (session !== ommegaCpuAppSession) return;
    const byPackage = new Map(ommegaCpuInventory.map(app => [app.packageName, app]));
    for (const app of apps) byPackage.set(app.packageName, app);
    ommegaCpuInventory = [...byPackage.values()].sort((a,b) => a.appName.localeCompare(b.appName));
    ommegaCpuSystemsLoaded = true; ommegaCpuRenderApps();
  } catch (error) {
    if (session === ommegaCpuAppSession) {
      get("ommega-cpu-system").checked = false;
      ommegaCpuStatus(ommegaUiLocalize("读取系统应用失败 / Could not load system apps") + ": " + error.message, true);
    }
  } finally {
    if (session === ommegaCpuAppSession) { ommegaCpuLoadingApps = false; ommegaCpuSync(); }
  }
}

let ommegaLocalPropsState = null, ommegaLocalPropsDraft = null, ommegaLocalPropsAppsDraft = null;
let ommegaLocalPropsBusy = false, ommegaLocalPropsLoadingApps = false;
let ommegaLocalPropsSession = 0, ommegaLocalPropsAppSession = 0;
let ommegaLocalPropsInventory = [], ommegaLocalPropsLimit = 40, ommegaLocalPropsSystemsLoaded = false;

function ommegaLocalPropsCommand(command, payload = null) {
  if (!["local-status", "local-write"].includes(command)) throw new Error("Unsupported device property command");
  const prefix = ['set -e',
    'ommega_cpu_writer="/data/adb/modules/ommega/libs/arm64-v8a/ommega-cpu-policy"',
    'if [ ! -x "$ommega_cpu_writer" ]; then ommega_cpu_writer="/data/adb/modules/ommega/libs/x86_64/ommega-cpu-policy"; fi',
    '[ -x "$ommega_cpu_writer" ] || { echo "CPU policy writer unavailable; install the complete A module" >&2; exit 1; }'];
  prefix.push(payload === null ? '"$ommega_cpu_writer" local-status' :
    "printf '%s' '" + ommegaSoterRemoteBase64(JSON.stringify(payload)) + "' | base64 -d | \"$ommega_cpu_writer\" local-write");
  return prefix.join("\n");
}

async function ommegaLocalPropsRead() {
  const response = await ommegaReadOnly(ommegaLocalPropsCommand("local-status"));
  if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not read device property scope");
  const state = JSON.parse(response.stdout);
  ommegaCpuValidate(state.config);
  if (state.original !== null && typeof state.original !== "string") throw new Error("Invalid device property response");
  if (state.engine !== "exp6" || typeof state.standalone_active !== "boolean") throw new Error("Incompatible CPU module");
  if (state.profile !== null && (!state.profile || typeof state.profile.manufacturer !== "string" || typeof state.profile.source !== "string"))
    throw new Error("Invalid device property profile");
  return state;
}

function ommegaLocalPropsStatus(message, apps = false) {
  const element = document.getElementById(apps ? "ommega-local-props-app-status" : "ommega-local-props-status");
  if (element) element.textContent = message;
}

function ommegaLocalPropsSync() {
  const get = id => document.getElementById(id);
  const policy = get("ommega-local-props-policy-dialog");
  if (!policy) return;
  for (const control of policy.querySelectorAll("button,input"))
    control.disabled = control.id !== "ommega-local-props-policy-back" && (ommegaLocalPropsBusy || !ommegaLocalPropsDraft && control.id !== "ommega-local-props-reload");
  if (ommegaLocalPropsDraft) get("ommega-local-props-enabled").checked = ommegaLocalPropsDraft.enabled;
  const profile = ommegaLocalPropsState?.profile;
  const profileReady = !!(profile?.manufacturer && profile?.source);
  get("ommega-local-props-save").disabled = ommegaLocalPropsBusy || !ommegaLocalPropsDraft ||
    ommegaLocalPropsDraft.enabled && (!profileReady || ommegaLocalPropsState?.standalone_active);
  get("ommega-local-props-scope-count").textContent = ommegaUiLocalize("已选应用 / Selected apps") + ": " + (ommegaLocalPropsDraft?.packages.length || 0);
  get("ommega-local-props-manufacturer").textContent = profile?.manufacturer || "—";
  get("ommega-local-props-source").textContent = profile?.source || "—";
  get("ommega-local-props-profile-note").textContent = ommegaUiLocalize(ommegaLocalPropsState?.standalone_active
    ? "独立 MaskCPU 仍已启用。请先停用独立模块，并在 A 重启后使用此入口。 / Standalone MaskCPU is active. Disable it and restart A before using this entry."
    : profileReady ? "制造商来自本机 Keybox 的 RKP 证书。 / The manufacturer comes from this device's keybox RKP certificate."
      : "Keybox 中没有可用的制造商信息。 / No manufacturer information is available in the keybox.");
  const summary = get("ommega-local-props-summary");
  if (ommegaLocalPropsState) summary.textContent = ommegaUiLocalize(ommegaLocalPropsState.config.enabled ? "已启用 / Enabled" : "已关闭 / Off") +
    " · " + ommegaLocalPropsState.config.packages.length + " " + ommegaUiLocalize("个应用 / apps");
  for (const control of get("ommega-local-props-app-dialog").querySelectorAll("button,input"))
    control.disabled = control.id !== "ommega-local-props-app-back" && (ommegaLocalPropsLoadingApps || ommegaLocalPropsBusy);
}

async function ommegaLocalPropsRefresh() {
  if (ommegaLocalPropsBusy) return;
  const session = ++ommegaLocalPropsSession;
  ommegaLocalPropsBusy = true; ommegaLocalPropsSync();
  ommegaLocalPropsStatus(ommegaUiLocalize("正在读取… / Loading…"));
  try {
    const state = await ommegaLocalPropsRead();
    if (session !== ommegaLocalPropsSession) return;
    ommegaLocalPropsState = state;
    ommegaLocalPropsDraft = {enabled:state.config.enabled, packages:[...state.config.packages]};
    ommegaLocalPropsStatus("");
  } catch (error) {
    if (session === ommegaLocalPropsSession) {
      ommegaLocalPropsState = null; ommegaLocalPropsDraft = null;
      ommegaLocalPropsStatus(ommegaUiLocalize("读取失败 / Could not load settings") + ": " + error.message);
      document.getElementById("ommega-local-props-summary").textContent = ommegaUiLocalize("状态不可用 / Status unavailable");
    }
  } finally { ommegaLocalPropsBusy = false; ommegaLocalPropsSync(); }
}

async function ommegaLocalPropsOpenPolicy() {
  const dialog = document.getElementById("ommega-local-props-policy-dialog");
  if (dialog.open) return;
  dialog.showModal();
  await ommegaLocalPropsRefresh();
}

async function ommegaLocalPropsSave() {
  if (ommegaLocalPropsBusy || !ommegaLocalPropsDraft || !ommegaLocalPropsState) return;
  const config = {enabled:ommegaLocalPropsDraft.enabled, packages:[...ommegaLocalPropsDraft.packages]};
  if (config.enabled && (!ommegaLocalPropsState.profile?.manufacturer || ommegaLocalPropsState.standalone_active)) return;
  ommegaLocalPropsBusy = true; ommegaLocalPropsSync();
  ommegaLocalPropsStatus(ommegaUiLocalize("正在保存… / Saving…"));
  try {
    const response = await _(ommegaLocalPropsCommand("local-write", {expected:ommegaLocalPropsState.original, replacement:ommegaCpuText(config)}));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not save device property scope");
    const state = await ommegaLocalPropsRead();
    if (ommegaCpuText(state.config) !== ommegaCpuText(config)) throw new Error("Device property scope readback did not match");
    ommegaLocalPropsState = state; ommegaLocalPropsDraft = {...state.config, packages:[...state.config.packages]};
    document.getElementById("ommega-local-props-policy-dialog").close();
  } catch (error) { ommegaLocalPropsStatus(ommegaUiLocalize("保存失败 / Could not save settings") + ": " + error.message); }
  finally { ommegaLocalPropsBusy = false; ommegaLocalPropsSync(); }
}

function ommegaLocalPropsRenderApps() {
  const get = id => document.getElementById(id);
  if (!ommegaLocalPropsAppsDraft) return;
  const query = get("ommega-local-props-search").value.trim().toLocaleLowerCase();
  const system = get("ommega-local-props-system").checked;
  const matches = ommegaLocalPropsInventory.filter(app => (system || !app.system) &&
    (app.appName + " " + app.packageName).toLocaleLowerCase().includes(query));
  const list = get("ommega-local-props-app-list"); list.replaceChildren();
  for (const app of matches.slice(0, ommegaLocalPropsLimit)) {
    const row = document.createElement("label"); row.className = "ommega-auth-app";
    const picture = document.createElement("span"); picture.className = "ommega-auth-icon"; picture.setAttribute("aria-hidden", "true");
    const fallback = document.createElement("span"); fallback.textContent = [...app.appName][0] || "A";
    const image = document.createElement("img"); image.alt = ""; image.width = 40; image.height = 40; image.loading = "lazy"; image.decoding = "async";
    picture.append(fallback, image); ommegaAuthLoadIcon(image, app.packageName);
    const name = document.createElement("span"); name.className = "ommega-auth-app-name";
    const title = document.createElement("strong"); title.textContent = app.appName;
    const pkg = document.createElement("small"); pkg.textContent = app.packageName; name.append(title, pkg);
    const check = document.createElement("input"); check.type = "checkbox"; check.checked = ommegaLocalPropsAppsDraft.has(app.packageName);
    check.setAttribute("aria-label", app.appName + " — " + app.packageName);
    check.addEventListener("change", () => {
      if (check.checked) ommegaLocalPropsAppsDraft.add(app.packageName); else ommegaLocalPropsAppsDraft.delete(app.packageName);
      ommegaLocalPropsStatus(ommegaUiLocalize("已选应用 / Selected apps") + ": " + ommegaLocalPropsAppsDraft.size, true);
    });
    row.append(picture, name, check); list.appendChild(row);
  }
  get("ommega-local-props-more").hidden = matches.length <= ommegaLocalPropsLimit;
  ommegaLocalPropsStatus(ommegaUiLocalize("匹配应用 / Matching apps") + ": " + matches.length + " · " +
    ommegaUiLocalize("已选 / Selected") + ": " + ommegaLocalPropsAppsDraft.size, true);
}

async function ommegaLocalPropsOpenApps() {
  if (ommegaLocalPropsBusy || !ommegaLocalPropsDraft) return;
  const session = ++ommegaLocalPropsAppSession;
  ommegaLocalPropsAppsDraft = new Set(ommegaLocalPropsDraft.packages);
  ommegaLocalPropsInventory = []; ommegaLocalPropsLimit = 40; ommegaLocalPropsSystemsLoaded = false;
  ommegaLocalPropsLoadingApps = true;
  const get = id => document.getElementById(id), dialog = get("ommega-local-props-app-dialog");
  get("ommega-local-props-search").value = ""; get("ommega-local-props-system").checked = false;
  get("ommega-local-props-app-list").replaceChildren(); get("ommega-local-props-more").hidden = true;
  dialog.showModal(); ommegaLocalPropsSync();
  ommegaLocalPropsStatus(ommegaUiLocalize("正在读取用户应用… / Loading user apps…"), true);
  try {
    const apps = await ommegaAuthReadApps("user");
    if (session !== ommegaLocalPropsAppSession || !dialog.open) return;
    const byPackage = new Map(apps.map(app => [app.packageName, app]));
    for (const pkg of ommegaLocalPropsAppsDraft) if (!byPackage.has(pkg)) byPackage.set(pkg, {packageName:pkg, appName:pkg, system:false});
    ommegaLocalPropsInventory = [...byPackage.values()].sort((a,b) => a.appName.localeCompare(b.appName));
    ommegaLocalPropsRenderApps();
  } catch (error) {
    if (session === ommegaLocalPropsAppSession) ommegaLocalPropsStatus(ommegaUiLocalize("读取应用失败，请返回重试 / Could not load apps; go back and retry") + ": " + error.message, true);
  } finally {
    if (session === ommegaLocalPropsAppSession) { ommegaLocalPropsLoadingApps = false; ommegaLocalPropsSync(); }
  }
}

async function ommegaLocalPropsToggleSystem() {
  const get = id => document.getElementById(id);
  ommegaLocalPropsLimit = 40;
  if (!get("ommega-local-props-system").checked || ommegaLocalPropsSystemsLoaded) { ommegaLocalPropsRenderApps(); return; }
  if (ommegaLocalPropsLoadingApps) return;
  const session = ommegaLocalPropsAppSession;
  ommegaLocalPropsLoadingApps = true; ommegaLocalPropsSync();
  try {
    const apps = await ommegaAuthReadApps("system");
    if (session !== ommegaLocalPropsAppSession) return;
    const byPackage = new Map(ommegaLocalPropsInventory.map(app => [app.packageName, app]));
    for (const app of apps) byPackage.set(app.packageName, app);
    ommegaLocalPropsInventory = [...byPackage.values()].sort((a,b) => a.appName.localeCompare(b.appName));
    ommegaLocalPropsSystemsLoaded = true; ommegaLocalPropsRenderApps();
  } catch (error) {
    if (session === ommegaLocalPropsAppSession) {
      get("ommega-local-props-system").checked = false;
      ommegaLocalPropsStatus(ommegaUiLocalize("读取系统应用失败 / Could not load system apps") + ": " + error.message, true);
    }
  } finally {
    if (session === ommegaLocalPropsAppSession) { ommegaLocalPropsLoadingApps = false; ommegaLocalPropsSync(); }
  }
}

// The active settings summary follows the published mode, not whichever mode
// was current when the panel was installed: refresh it again after a switch.
async function ommegaRefreshPropertySummary() {
  const mode = await ommegaRefreshRelayMode();
  if (!document.getElementById("ommega-cpu-mask")) return;
  if (mode === "remote" && !document.getElementById("ommega-cpu-policy-dialog")?.open) await ommegaCpuRefresh();
  if (mode === "local" && !document.getElementById("ommega-local-props-policy-dialog")?.open) await ommegaLocalPropsRefresh();
}

function ommegaInstallCpuMask() {
  const slot = document.getElementById("om-cpu-mask-slot");
  if (!slot || document.getElementById("ommega-cpu-mask")) return false;
  const panel = document.createElement("section"); panel.id = "ommega-cpu-mask";
  const back = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m14 5-7 7 7 7"/></svg>';
  const forward = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m9 5 7 7-7 7"/></svg>';
  panel.innerHTML = ommegaUiLocalizeHtml(
    '<button type="button" id="ommega-cpu-open" class="om-action om-props-remote"><span>CPU 与设备属性 / CPU and device properties<small id="ommega-cpu-summary">正在读取… / Loading…</small></span>' + forward + '</button>' +
    '<button type="button" id="ommega-local-props-open" class="om-action om-props-local"><span>设备属性 / Device properties<small id="ommega-local-props-summary">正在读取… / Loading…</small></span>' + forward + '</button>' +
    '<dialog id="ommega-cpu-policy-dialog" class="ommega-auth-modal" aria-labelledby="ommega-cpu-heading" data-om-return-focus="ommega-cpu-open">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-cpu-policy-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-cpu-heading">CPU 与设备属性 / CPU and device properties</h2></header>' +
    '<div class="ommega-auth-policy-content"><label class="ommega-cpu-enable"><input type="checkbox" role="switch" id="ommega-cpu-enabled"><span><strong>启用应用属性视图 / Enable app property view</strong><small>仅对下方选定的应用生效。 / Applies only to the apps selected below.</small></span></label>' +
    '<button type="button" id="ommega-cpu-apps" class="om-action"><span>选择作用域 / Choose scope<small id="ommega-cpu-scope-count"></small></span>' + forward + '</button>' +
    '<h3>B 端设备 / B device</h3><dl class="ommega-cpu-properties">' +
    '<dt>CPU</dt><dd id="ommega-cpu-b-soc">—</dd><dt>型号 / Model</dt><dd id="ommega-cpu-b-model">—</dd>' +
    '<dt>品牌 / Brand</dt><dd id="ommega-cpu-b-brand">—</dd><dt>设备 / Device</dt><dd id="ommega-cpu-b-device">—</dd>' +
    '<dt>产品 / Product</dt><dd id="ommega-cpu-b-product">—</dd><dt>制造商 / Manufacturer</dt><dd id="ommega-cpu-b-manufacturer">—</dd></dl>' +
    '<p class="ommega-auth-note" id="ommega-cpu-profile-note"></p><p class="ommega-auth-note">使用 exp6。需要启用 Zygisk；保存后重新打开目标应用生效。此作用域独立于 KeyMint 作用域和全局开关。 / Uses exp6. Requires Zygisk; reopen target apps after saving. This scope is independent of the KeyMint scope and its global switch.</p>' +
    '<div id="ommega-cpu-status" role="status" aria-live="polite"></div><div class="ommega-auth-actions"><button type="button" id="ommega-cpu-reload" class="om-button secondary">重新读取 / Reload</button><button type="button" id="ommega-cpu-save" class="om-button">保存设置 / Save settings</button></div></div></dialog>' +
    '<dialog id="ommega-cpu-app-dialog" class="ommega-auth-modal" aria-labelledby="ommega-cpu-app-heading" data-om-return-focus="ommega-cpu-apps">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-cpu-app-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-cpu-app-heading">选择作用域 / Choose scope</h2><button type="button" id="ommega-cpu-app-confirm" class="om-button">确认 / Confirm</button></header>' +
    '<div class="ommega-auth-app-filters"><label for="ommega-cpu-search">搜索应用名称或包名 / Search app name or package</label><input id="ommega-cpu-search" type="search" autocomplete="off">' +
    '<label class="ommega-auth-system-option"><input id="ommega-cpu-system" type="checkbox" role="switch"><span>显示系统应用 / Show system apps</span></label>' +
    '<small>确认范围后，返回上一级保存设置。 / Confirm the scope, then save settings in the previous dialog.</small><div id="ommega-cpu-app-status" role="status" aria-live="polite"></div></div>' +
    '<div id="ommega-cpu-app-list"></div><button type="button" id="ommega-cpu-more" class="om-button secondary" hidden>显示更多 / Show more</button></dialog>');
  slot.appendChild(panel);
  panel.insertAdjacentHTML('beforeend', ommegaUiLocalizeHtml(
    '<dialog id="ommega-local-props-policy-dialog" class="ommega-auth-modal" aria-labelledby="ommega-local-props-heading" data-om-return-focus="ommega-local-props-open">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-local-props-policy-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-local-props-heading">设备属性 / Device properties</h2></header>' +
    '<div class="ommega-auth-policy-content"><label class="ommega-cpu-enable"><input type="checkbox" role="switch" id="ommega-local-props-enabled"><span><strong>启用设备属性视图 / Enable device property view</strong><small>仅对下方选定的应用生效。 / Applies only to the apps selected below.</small></span></label>' +
    '<button type="button" id="ommega-local-props-apps" class="om-action"><span>选择作用域 / Choose scope<small id="ommega-local-props-scope-count"></small></span>' + forward + '</button>' +
    '<h3>Keybox</h3><dl class="ommega-cpu-properties"><dt>制造商 / Manufacturer</dt><dd id="ommega-local-props-manufacturer">—</dd><dt>来源 / Source</dt><dd id="ommega-local-props-source">—</dd></dl>' +
    '<p class="ommega-auth-note" id="ommega-local-props-profile-note"></p><p class="ommega-auth-note">本机模式仅替换制造商及专用于证明的制造商属性的显示值，不影响 KeyMint 证明：请求的证明 ID 仍按预置值校验，不匹配返回 CANNOT_ATTEST_IDS。保存后重新打开目标应用生效。 / Local mode replaces only the display value of the manufacturer and its attestation-specific property; KeyMint attestation is unaffected: requested IDs are still checked against the provisioned values and a mismatch returns CANNOT_ATTEST_IDS. Reopen target apps after saving.</p>' +
    '<div id="ommega-local-props-status" role="status" aria-live="polite"></div><div class="ommega-auth-actions"><button type="button" id="ommega-local-props-reload" class="om-button secondary">重新读取 / Reload</button><button type="button" id="ommega-local-props-save" class="om-button">保存设置 / Save settings</button></div></div></dialog>'));
  panel.insertAdjacentHTML('beforeend', ommegaUiLocalizeHtml(
    '<dialog id="ommega-local-props-app-dialog" class="ommega-auth-modal" aria-labelledby="ommega-local-props-app-heading" data-om-return-focus="ommega-local-props-apps">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-local-props-app-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-local-props-app-heading">选择作用域 / Choose scope</h2><button type="button" id="ommega-local-props-app-confirm" class="om-button">确认 / Confirm</button></header>' +
    '<div class="ommega-auth-app-filters"><label for="ommega-local-props-search">搜索应用名称或包名 / Search app name or package</label><input id="ommega-local-props-search" type="search" autocomplete="off">' +
    '<label class="ommega-auth-system-option"><input id="ommega-local-props-system" type="checkbox" role="switch"><span>显示系统应用 / Show system apps</span></label>' +
    '<small>确认范围后，返回上一级保存设置。 / Confirm the scope, then save settings in the previous dialog.</small><div id="ommega-local-props-app-status" role="status" aria-live="polite"></div></div>' +
    '<div id="ommega-local-props-app-list"></div><button type="button" id="ommega-local-props-more" class="om-button secondary" hidden>显示更多 / Show more</button></dialog>'));

  const get = id => document.getElementById(id);
  get("ommega-cpu-open").addEventListener("click", ommegaCpuOpenPolicy);
  get("ommega-cpu-reload").addEventListener("click", ommegaCpuRefresh);
  get("ommega-cpu-save").addEventListener("click", ommegaCpuSave);
  get("ommega-cpu-apps").addEventListener("click", ommegaCpuOpenApps);
  get("ommega-cpu-policy-back").addEventListener("click", () => get("ommega-cpu-policy-dialog").close());
  get("ommega-cpu-app-back").addEventListener("click", () => get("ommega-cpu-app-dialog").close());
  get("ommega-cpu-app-dialog").addEventListener("close", () => {
    ++ommegaCpuAppSession; ommegaCpuLoadingApps = false; ommegaCpuAppsDraft = null; ommegaCpuSync();
  });
  get("ommega-cpu-enabled").addEventListener("change", () => {
    if (ommegaCpuDraft) ommegaCpuDraft.enabled = get("ommega-cpu-enabled").checked;
    ommegaCpuStatus(ommegaUiLocalize("设置尚未保存 / Settings not saved yet")); ommegaCpuSync();
  });
  get("ommega-cpu-app-confirm").addEventListener("click", () => {
    if (!ommegaCpuAppsDraft || ommegaCpuLoadingApps) return;
    ommegaCpuDraft.packages = [...ommegaCpuAppsDraft].sort();
    get("ommega-cpu-app-dialog").close();
    ommegaCpuStatus(ommegaUiLocalize("范围已确认，请保存设置 / Scope confirmed; save settings")); ommegaCpuSync();
  });
  get("ommega-cpu-search").addEventListener("input", () => { ommegaCpuLimit = 40; ommegaCpuRenderApps(); });
  get("ommega-cpu-system").addEventListener("change", ommegaCpuToggleSystem);
  get("ommega-cpu-more").addEventListener("click", () => { ommegaCpuLimit += 40; ommegaCpuRenderApps(); });
  get("ommega-local-props-open").addEventListener("click", ommegaLocalPropsOpenPolicy);
  get("ommega-local-props-reload").addEventListener("click", ommegaLocalPropsRefresh);
  get("ommega-local-props-save").addEventListener("click", ommegaLocalPropsSave);
  get("ommega-local-props-apps").addEventListener("click", ommegaLocalPropsOpenApps);
  get("ommega-local-props-policy-back").addEventListener("click", () => get("ommega-local-props-policy-dialog").close());
  get("ommega-local-props-app-back").addEventListener("click", () => get("ommega-local-props-app-dialog").close());
  get("ommega-local-props-app-dialog").addEventListener("close", () => {
    ++ommegaLocalPropsAppSession; ommegaLocalPropsLoadingApps = false; ommegaLocalPropsAppsDraft = null; ommegaLocalPropsSync();
  });
  get("ommega-local-props-enabled").addEventListener("change", () => {
    if (ommegaLocalPropsDraft) ommegaLocalPropsDraft.enabled = get("ommega-local-props-enabled").checked;
    ommegaLocalPropsStatus(ommegaUiLocalize("设置尚未保存 / Settings not saved yet")); ommegaLocalPropsSync();
  });
  get("ommega-local-props-app-confirm").addEventListener("click", () => {
    if (!ommegaLocalPropsAppsDraft || ommegaLocalPropsLoadingApps) return;
    ommegaLocalPropsDraft.packages = [...ommegaLocalPropsAppsDraft].sort();
    get("ommega-local-props-app-dialog").close();
    ommegaLocalPropsStatus(ommegaUiLocalize("范围已确认，请保存设置 / Scope confirmed; save settings")); ommegaLocalPropsSync();
  });
  get("ommega-local-props-search").addEventListener("input", () => { ommegaLocalPropsLimit = 40; ommegaLocalPropsRenderApps(); });
  get("ommega-local-props-system").addEventListener("change", ommegaLocalPropsToggleSystem);
  get("ommega-local-props-more").addEventListener("click", () => { ommegaLocalPropsLimit += 40; ommegaLocalPropsRenderApps(); });
  return true;
}

ommegaInstallCpuMask();
if (typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaInstallCpuMask);
// The relay/local switch lives in the remote configuration dialog; closing it
// or returning to the settings page re-resolves the mode and refreshes only the
// active summary.
if (typeof document !== "undefined") document.addEventListener("close", event => {
  if (event.target?.id === "remote-config-dialog") void ommegaRefreshPropertySummary();
}, true);
if (typeof window !== "undefined") window.addEventListener("hashchange", () => {
  if (typeof location !== "undefined" && location.hash === "#om-settings") void ommegaRefreshPropertySummary();
});

// Global boot-time declarations. Saving never changes the running framework.
let ommegaCapabilityState = null, ommegaCapabilityDraft = null;
let ommegaCapabilityBusy = false, ommegaCapabilitySaving = false, ommegaCapabilitySession = 0;

function ommegaCapabilityValidate(config) {
  if (!config || typeof config.strongbox !== "boolean" ||
      typeof config.device_id_attestation !== "boolean" ||
      config.strongbox_hal_stop !== undefined && typeof config.strongbox_hal_stop !== "boolean")
    throw new Error("Invalid system capability settings");
  return config;
}

// The opt-in StrongBox HAL stop is written only when it applies, so policies
// without it keep the original two-key format.
function ommegaCapabilityText(config) {
  ommegaCapabilityValidate(config);
  return "version=1\nstrongbox=" + config.strongbox +
    "\ndevice_id_attestation=" + config.device_id_attestation + "\n" +
    (config.strongbox && config.strongbox_hal_stop ? "strongbox_hal_stop=true\n" : "");
}

function ommegaCapabilityNormalize(config) {
  return {...config, strongbox_hal_stop: Boolean(config.strongbox && config.strongbox_hal_stop)};
}

function ommegaCapabilityCommand(command, payload = null) {
  if (!["status", "write"].includes(command) || (command === "write") !== (payload !== null))
    throw new Error("Unsupported system capability command");
  const lines = ['set -e',
    'ommega_capability_writer="/data/adb/modules/ommega/libs/arm64-v8a/ommega-capability-policy"',
    'if [ ! -x "$ommega_capability_writer" ]; then ommega_capability_writer="/data/adb/modules/ommega/libs/x86_64/ommega-capability-policy"; fi',
    '[ -x "$ommega_capability_writer" ] || { echo "System capability writer unavailable; install the complete A module" >&2; exit 1; }'];
  lines.push(command === "status" ? '"$ommega_capability_writer" status' :
    "printf '%s' '" + ommegaSoterRemoteBase64(JSON.stringify(payload)) + "' | base64 -d | \"$ommega_capability_writer\" write");
  return lines.join("\n");
}

async function ommegaCapabilityRead() {
  const response = await ommegaReadOnly(ommegaCapabilityCommand("status"));
  if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not read system capability settings");
  const state = JSON.parse(response.stdout);
  ommegaCapabilityValidate(state.config);
  state.config = ommegaCapabilityNormalize(state.config);
  if (state.mounted !== null) ommegaCapabilityValidate(state.mounted);
  if (state.original !== null && typeof state.original !== "string" ||
      state.mount_error !== null && typeof state.mount_error !== "string") throw new Error("Invalid system capability response");
  return state;
}

function ommegaCapabilityStatus(message) {
  const status = document.getElementById("ommega-capability-status");
  if (status) status.textContent = message;
}

function ommegaCapabilityRuntimeText(state) {
  if (!state || (!state.hal && !state.vintf)) return "";
  const mountedStrongbox = Boolean(state.mounted && state.mounted.strongbox);
  const parts = [];
  if (mountedStrongbox) {
    const hal = state.hal;
    if (hal && typeof hal === "object") {
      const svc = typeof hal.service === "string" && hal.service ? " (" + hal.service + ")" : "";
      const reason = typeof hal.reason === "string" && hal.reason ? ": " + hal.reason : "";
      if (hal.state === "hal_stop_disabled") {
        parts.push(ommegaUiLocalize(
          "未开启 StrongBox HAL 停用，ServiceManager 仍可见 StrongBox 注册项 / StrongBox HAL stop is off; ServiceManager still lists StrongBox"));
      } else if (hal.state === "stopped" && hal.strongbox_registered === false) {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 已停用" + svc + "，ServiceManager 无注册项 / StrongBox HAL stopped" + svc + "; not registered in ServiceManager"));
      } else if (hal.state === "not_present") {
        parts.push(ommegaUiLocalize("当前设备无 StrongBox HAL / No StrongBox HAL present on this device"));
      } else if (hal.state === "skipped_unsafe" || hal.state === "unsafe") {
        parts.push(ommegaUiLocalize(
          "已跳过停用 StrongBox HAL（安全校验未通过" + reason + "），系统声明与 Keystore2 拦截仍生效 / StrongBox HAL kept running (safety check skipped" + reason + "); feature and Keystore2 masking stay active"));
      } else if (hal.state === "skipped_unmounted") {
        parts.push(ommegaUiLocalize(
          "系统配置未挂载，未停用 StrongBox HAL / System configuration not mounted; StrongBox HAL kept running"));
      } else if (hal.state === "respawned" || hal.strongbox_registered === true) {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 仍在运行或已被按需拉起" + svc + " / StrongBox HAL is running or respawned" + svc));
      } else if (hal.state === "waiting_unlock") {
        parts.push(ommegaUiLocalize(
          "等待本次开机首次解锁后再停用 StrongBox HAL / StrongBox HAL stop waits for the first unlock of this boot"));
      } else if (hal.state === "stopping" || hal.state === "restored_temporarily") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 状态切换中" + svc + " / StrongBox HAL transition in progress" + svc));
      } else if (hal.state === "stop_incomplete" || hal.state === "error") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 未完全停用" + svc + reason + " / StrongBox HAL did not stop cleanly" + svc + reason));
      } else if (hal.state === "restore_failed") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 恢复失败" + svc + reason + "，已暂停 keystore2 重启 / StrongBox HAL restore failed" + svc + reason + "; keystore2 restart withheld"));
      } else if (hal.state === "not_running") {
        parts.push(ommegaUiLocalize(
          "StrongBox HAL 未运行，且不是本次开机由 Ommega 停用" + svc + " / StrongBox HAL is not running and was not stopped by Ommega in this boot" + svc));
      } else if (hal.state === "unknown" || hal.strongbox_registered === null) {
        parts.push(ommegaUiLocalize(
          "无法读取 ServiceManager 注册表，StrongBox HAL 状态未知" + svc + " / ServiceManager registry unavailable; StrongBox HAL state unknown" + svc));
      }
    }
    const vintf = state.vintf;
    if (vintf && typeof vintf === "object") {
      const count = Array.isArray(vintf.overlaid_vintf) ? vintf.overlaid_vintf.length : 0;
      if (count > 0) {
        parts.push(vintf.declared_on_disk
          ? ommegaUiLocalize(
            "VINTF 覆盖已准备 " + count + " 项，但当前挂载视图仍可见 StrongBox 声明 / Prepared " + count + " VINTF overlay(s), but StrongBox is still visible on disk")
          : ommegaUiLocalize(
            "VINTF 已覆盖 " + count + " 个清单文件（卸载模块挂载的应用仍可能读到原分区 XML） / Overlaid " + count + " VINTF manifest(s) (apps with module mounts unmounted may still read raw partition XML)"));
      } else if (vintf.declared_on_disk) {
        parts.push(ommegaUiLocalize(
          "当前挂载视图仍可见 StrongBox VINTF 声明 / StrongBox VINTF declaration is still visible in the current mount view"));
      }
      const skipped = (Array.isArray(vintf.unsupported_overlays) ? vintf.unsupported_overlays.length : 0) +
        (Array.isArray(vintf.overlay_errors) ? vintf.overlay_errors.length : 0);
      if (skipped > 0) {
        parts.push(ommegaUiLocalize(
          skipped + " 个覆盖无法由当前模块管理器挂载或写入 / " + skipped + " overlay(s) could not be mounted or written by this module manager"));
      }
      if (vintf.metamodule_mirror === "missing" || vintf.metamodule_mirror === "failed") {
        parts.push(ommegaUiLocalize(
          "meta-overlayfs 挂载树在准备阶段不可用，覆盖可能未生效 / meta-overlayfs mount tree was unavailable during preparation; overlays may not apply"));
      }
    }
  } else if (state.config && state.config.strongbox) {
    parts.push(state.config.strongbox_hal_stop
      ? ommegaUiLocalize(
        "StrongBox 的 VINTF 覆盖与 HAL 停用将在下次重启后生效 / StrongBox VINTF overlays and HAL stop take effect after the next restart")
      : ommegaUiLocalize(
        "StrongBox 的 VINTF 覆盖将在下次重启后生效 / StrongBox VINTF overlays take effect after the next restart"));
  }
  if (mountedStrongbox && state.config && state.config.strongbox_hal_stop !== Boolean(state.hal_stop_active)) {
    parts.push(ommegaUiLocalize(
      "HAL 停用设置的更改将在下次重启后生效 / The HAL stop change takes effect after the next restart"));
  }
  return parts.join(" · ");
}

function ommegaCapabilitySync() {
  const get = id => document.getElementById(id), dialog = get("ommega-capability-dialog");
  if (!dialog) return;
  dialog.setAttribute("aria-busy", String(ommegaCapabilityBusy));
  for (const control of dialog.querySelectorAll("button,input")) {
    control.disabled = control.id === "ommega-capability-back" ? ommegaCapabilitySaving :
      ommegaCapabilityBusy || !ommegaCapabilityDraft && control.id !== "ommega-capability-reload";
  }
  if (ommegaCapabilityDraft) {
    get("ommega-capability-strongbox").checked = ommegaCapabilityDraft.strongbox;
    get("ommega-capability-device-id").checked = ommegaCapabilityDraft.device_id_attestation;
    const halStop = get("ommega-capability-strongbox-hal");
    if (halStop) {
      halStop.checked = Boolean(ommegaCapabilityDraft.strongbox && ommegaCapabilityDraft.strongbox_hal_stop);
      // The sub-option applies only while StrongBox itself is masked.
      if (!ommegaCapabilityDraft.strongbox) halStop.disabled = true;
    }
  }
  if (ommegaCapabilityState) {
    const count = Number(ommegaCapabilityState.config.strongbox) + Number(ommegaCapabilityState.config.device_id_attestation);
    get("ommega-capability-summary").textContent = count ?
      ommegaUiLocalize("已选屏蔽项 / Selected masks") + ": " + count + " / 2" :
      ommegaUiLocalize("未启用屏蔽 / No masks enabled");
    get("ommega-capability-mount-note").textContent = ommegaCapabilityState.mount_error ||
      (ommegaCapabilityState.mounted === null ? ommegaUiLocalize(
        "系统配置尚未挂载。请确认模块管理器已启用系统挂载支持，并重启设备。 / System configuration is not mounted. Enable system file mounting in your module manager and restart the device.") : "");
    const runtimeNote = get("ommega-capability-runtime-note");
    if (runtimeNote) runtimeNote.textContent = ommegaCapabilityRuntimeText(ommegaCapabilityState);
  }
}

async function ommegaCapabilityRefresh() {
  if (ommegaCapabilityBusy) return;
  const session = ++ommegaCapabilitySession;
  ommegaCapabilityBusy = true; ommegaCapabilitySync();
  ommegaCapabilityStatus(ommegaUiLocalize("正在读取… / Loading…"));
  try {
    const state = await ommegaCapabilityRead();
    if (session !== ommegaCapabilitySession) return;
    ommegaCapabilityState = state; ommegaCapabilityDraft = {...state.config};
    if (typeof ommegaAuthOnCapabilityChange === "function") await ommegaAuthOnCapabilityChange();
    ommegaCapabilityStatus("");
  } catch (error) {
    if (session === ommegaCapabilitySession) {
      ommegaCapabilityState = null; ommegaCapabilityDraft = null;
      ommegaCapabilityStatus(ommegaUiLocalize("读取失败，请重试 / Could not load settings; retry") + ": " + error.message);
      document.getElementById("ommega-capability-summary").textContent = ommegaUiLocalize("状态不可用 / Status unavailable");
    }
  } finally {
    if (session === ommegaCapabilitySession) { ommegaCapabilityBusy = false; ommegaCapabilitySync(); }
  }
}

async function ommegaCapabilityOpen() {
  const dialog = document.getElementById("ommega-capability-dialog");
  if (dialog.open || ommegaCapabilitySaving) return;
  dialog.showModal();
  await ommegaCapabilityRefresh();
  if (dialog.open) document.getElementById(ommegaCapabilityDraft ? "ommega-capability-strongbox" : "ommega-capability-reload").focus();
}

async function ommegaCapabilitySave() {
  if (ommegaCapabilityBusy || !ommegaCapabilityState || !ommegaCapabilityDraft) return;
  const config = ommegaCapabilityNormalize(ommegaCapabilityDraft);
  ommegaCapabilityBusy = true; ommegaCapabilitySaving = true; ommegaCapabilitySync();
  ommegaCapabilityStatus(ommegaUiLocalize("正在保存… / Saving…"));
  try {
    const response = await _(ommegaCapabilityCommand("write", {
      expected:ommegaCapabilityState.original, replacement:ommegaCapabilityText(config)
    }));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Could not save system capability settings");
    const state = await ommegaCapabilityRead();
    if (ommegaCapabilityText(state.config) !== ommegaCapabilityText(config)) throw new Error("System capability readback did not match");
    ommegaCapabilityState = state; ommegaCapabilityDraft = {...state.config};
    if (typeof ommegaAuthOnCapabilityChange === "function") await ommegaAuthOnCapabilityChange();
    ommegaCapabilityStatus(ommegaUiLocalize("已保存，重启设备后生效。 / Saved. Restart the device to apply these settings."));
  } catch (error) {
    ommegaCapabilityStatus(ommegaUiLocalize("保存失败，请重新读取后重试 / Could not save; reload and retry") + ": " + error.message);
  } finally { ommegaCapabilityBusy = false; ommegaCapabilitySaving = false; ommegaCapabilitySync(); }
}

function ommegaInstallCapabilityMask() {
  const slot = document.getElementById("om-capability-mask-slot");
  if (!slot || typeof slot.appendChild !== "function" || document.getElementById("ommega-capability-mask")) return false;
  const panel = document.createElement("section"); panel.id = "ommega-capability-mask";
  const back = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m14 5-7 7 7 7"/></svg>';
  const forward = '<svg class="icon" viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true"><path d="m9 5 7 7-7 7"/></svg>';
  const shield = '<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 2.8 19 5.5v5.7c0 4.4-2.6 7.8-7 10-4.4-2.2-7-5.6-7-10V5.5L12 2.8Z"/><path d="m9 12 2 2 4-4"/></svg>';
  panel.innerHTML = ommegaUiLocalizeHtml(
    '<button type="button" id="ommega-capability-open" class="action-row"><span class="row-icon">' + shield + '</span><span class="row-text"><strong>系统能力屏蔽 / System capability mask</strong><small id="ommega-capability-summary">正在读取… / Loading…</small></span>' + forward + '</button>' +
    '<dialog id="ommega-capability-dialog" class="ommega-auth-modal" aria-labelledby="ommega-capability-heading" aria-describedby="ommega-capability-note" data-om-return-focus="ommega-capability-open">' +
    '<header class="ommega-auth-toolbar"><button type="button" id="ommega-capability-back" class="om-button secondary">' + back + '<span>返回 / Back</span></button><h2 id="ommega-capability-heading">系统能力屏蔽 / System capability mask</h2></header>' +
    '<div class="ommega-auth-policy-content"><p id="ommega-capability-note" class="ommega-auth-note">开启开关以隐藏对应能力声明，对所有应用生效。开启 StrongBox 屏蔽后，重启时还会覆盖对应 VINTF 清单。保存后需重启设备。 / Turn on a switch to hide that capability from all apps. Masking StrongBox also overlays its VINTF declarations. Restart the device after saving.</p>' +
    '<label class="ommega-capability-row"><span><strong>屏蔽 StrongBox / Mask StrongBox</strong><small id="ommega-capability-strongbox-id" class="ommega-capability-id">android.hardware.strongbox_keystore</small></span><input type="checkbox" role="switch" class="ommega-capability-switch" id="ommega-capability-strongbox" aria-describedby="ommega-capability-strongbox-id"></label>' +
    '<label class="ommega-capability-row"><span><strong>同时停用 StrongBox HAL（实验性） / Also stop StrongBox HAL (experimental)</strong><small id="ommega-capability-strongbox-hal-note" class="ommega-capability-id">本次开机首次解锁后，仅在安全校验通过时停用独立的 StrongBox HAL，使 ServiceManager 不再列出 StrongBox。rkpd 后台预取会挂起；Weaver 与 StrongBox 共用安全芯片的机型需自行验证 PIN 解锁。 / After the first unlock of each boot, stops an isolated StrongBox HAL only when safety checks pass, so ServiceManager no longer lists StrongBox. rkpd background prefetch stalls; on devices whose Weaver shares the secure element, verify PIN unlock yourself.</small></span><input type="checkbox" role="switch" class="ommega-capability-switch" id="ommega-capability-strongbox-hal" aria-describedby="ommega-capability-strongbox-hal-note"></label>' +
    '<label class="ommega-capability-row"><span><strong>屏蔽设备 ID 证明 / Mask device ID attestation</strong><small id="ommega-capability-device-id-name" class="ommega-capability-id">android.software.device_id_attestation</small></span><input type="checkbox" role="switch" class="ommega-capability-switch" id="ommega-capability-device-id" aria-describedby="ommega-capability-device-id-name"></label>' +
    '<p id="ommega-capability-mount-note" class="ommega-auth-note"></p>' +
    '<p id="ommega-capability-runtime-note" class="ommega-auth-note"></p>' +
    '<p class="ommega-auth-note">若已启用独立的能力屏蔽模块，请先停用，再使用此处控制。 / Disable any standalone capability mask module before using these controls.</p>' +
    '<div id="ommega-capability-status" role="status" aria-live="polite" aria-atomic="true"></div>' +
    '<div class="ommega-auth-actions"><button type="button" id="ommega-capability-reload" class="om-button secondary">重新读取 / Reload</button><button type="button" id="ommega-capability-save" class="om-button">保存设置 / Save settings</button></div></div></dialog>');
  slot.appendChild(panel);
  const get = id => document.getElementById(id), dialog = get("ommega-capability-dialog");
  get("ommega-capability-open").addEventListener("click", ommegaCapabilityOpen);
  get("ommega-capability-reload").addEventListener("click", ommegaCapabilityRefresh);
  get("ommega-capability-save").addEventListener("click", ommegaCapabilitySave);
  get("ommega-capability-back").addEventListener("click", () => dialog.close());
  dialog.addEventListener("cancel", event => { if (ommegaCapabilitySaving) event.preventDefault(); });
  dialog.addEventListener("close", () => {
    if (!ommegaCapabilitySaving) {
      ++ommegaCapabilitySession; ommegaCapabilityBusy = false; ommegaCapabilityDraft = null;
    }
    get("ommega-capability-open").focus();
  });
  for (const [id, key] of [["strongbox", "strongbox"], ["device-id", "device_id_attestation"], ["strongbox-hal", "strongbox_hal_stop"]]) {
    get("ommega-capability-" + id).addEventListener("change", event => {
      if (ommegaCapabilityDraft) {
        ommegaCapabilityDraft[key] = event.target.checked;
        if (key === "strongbox" && !event.target.checked) ommegaCapabilityDraft.strongbox_hal_stop = false;
      }
      ommegaCapabilityStatus(ommegaUiLocalize("设置尚未保存 / Settings not saved yet"));
      ommegaCapabilitySync();
    });
  }
  document.addEventListener("ommega-app-changes", event => {
    if (dialog.open && ommegaCapabilityDraft && ommegaCapabilityState &&
        ommegaCapabilityText(ommegaCapabilityDraft) !== ommegaCapabilityText(ommegaCapabilityState.config)) event.detail.dirty = true;
  });
  ommegaCapabilityRefresh();
  return true;
}

ommegaInstallCapabilityMask();
if (typeof window !== "undefined") window.addEventListener("ommega-settings-ready", ommegaInstallCapabilityMask);

// Per-app settings are an adapter around the existing A-side policy writers.
// Scope, security mode, auth signing and CPU scope remain separate policies.
const OMMEGA_APP_TARGET = "/data/adb/ommega/ommegadata/target.txt";
const OMMEGA_SYSTEM_APPS = "/data/adb/ommega/ommegadata/system_app";
const OMMEGA_LOCAL_KEYGEN = "/data/adb/ommega/ommegadata/data/local-keygen.txt";
const OMMEGA_SOTER_TYPES = {local:["本地随机","Local"],key:["私钥","Key"],relay:["中继","Relay"]};
function ommegaSoterPolicy(operation,payload=null,packageName=null) {
  const detail={operation,payload,package:packageName,promise:null};
  document.dispatchEvent(new CustomEvent("ommega-soter-policy",{detail}));
  return detail.promise || Promise.reject(new Error(ommegaDetailText("SOTER 管理接口尚未就绪，请重新打开页面。","SOTER management is not ready; reopen this page.")));
}
async function ommegaLoadSoterOptions(pkg,session) {
  const host=document.getElementById("om-detail-soter-options");if(!host)return;
  let base;
  try {base=await ommegaSoterPolicy("soter-read",null,pkg);} catch(error) {
    if(!ommegaDetailCurrent(session)||document.getElementById("om-detail-soter-options")!==host)return;
    host.innerHTML=ommegaDetailRow(ommegaDetailText("默认","Default"),ommegaDetailText("读取失败，未修改当前分配。","Read failed; the current assignment is unchanged."),'<input type="radio" name="om-app-soter" value="" disabled>');
    ommegaDetailMessage("om-detail-soter-status",String(error.message||error),true);return;
  }
  if(!ommegaDetailCurrent(session)||document.getElementById("om-detail-soter-options")!==host)return;
  const store=base.store,current=store.apps[pkg]||"";
  const radio=(value,title,description,disabled)=>ommegaDetailRow(title,description,'<input type="radio" name="om-app-soter" value="'+ommegaEsc(value)+'"'+(current===value?' checked':'')+(disabled?' disabled':'')+'>');
  const inherited=store.identities.find(i=>i.id===store.default);
  const description=inherited?ommegaDetailText("跟随默认身份：","Default identity: ")+inherited.name:ommegaDetailText("使用兼容的全局 SOTER 配置。","Use the legacy global SOTER configuration.");
  let body=radio("",ommegaDetailText("默认","Default"),description,!store.identities.length);
  for(const item of store.identities) {
    const type=OMMEGA_SOTER_TYPES[item.type]||[item.type,item.type];const state=base.status[item.id];
    const hint=ommegaDetailText(type[0],type[1])+(state?.ready?'':ommegaDetailText(" · 尚未配置完整"," · incomplete"));
    body+=radio(item.id,item.name,hint,!state?.ready);
  }
  if(!store.identities.length)body+='<p class="om-detail-status">'+ommegaDetailText("还没有添加身份，请在「设置 → SOTER」里添加。","No identities yet. Add one under Settings → SOTER.")+'</p>';
  body+='<p class="om-detail-status">'+ommegaDetailText("切换身份会作废旧注册与签名会话。共享 UID 的应用必须使用同一身份。","Switching invalidates old registrations and sign sessions. Apps sharing a UID must use the same identity.")+'</p>';
  // While SOTER is switched off nothing an application asks for reaches the TA,
  // so the card must not look like a live choice.
  if (base.enabled === false) {
    host.innerHTML = ommegaDetailRow(ommegaDetailText("默认","Default"),
      ommegaDetailText("SOTER 已在「设置 → SOTER」中关闭，所有应用暂时回落到原厂 HAL。","SOTER is switched off under Settings → SOTER; every app falls back to the stock HAL."),
      '<input type="radio" name="om-app-soter" value="" checked disabled>') +
      '<p class="om-detail-status">' + ommegaDetailText("启用后这里的选择才会生效。","These choices apply again once it is enabled.") + '</p>';
    return;
  }
  host.innerHTML=body;
  let saving=false;
  host.querySelectorAll('input[name="om-app-soter"]').forEach(input=>{
    input.onchange=async()=>{
      if(saving)return;saving=true;
      const controls=[...host.querySelectorAll('input[name="om-app-soter"]')];controls.forEach(i=>i.disabled=true);
      const previous=base.store.apps[pkg]||"";
      try {
        if(!window.confirm(ommegaDetailText("切换 SOTER 身份可能需要重新开通应用内指纹功能。继续？","Changing the SOTER identity may require registering fingerprint features again. Continue?")))return;
        const group=base.shared?.[pkg]||[pkg];
        if(group.length>1&&!window.confirm(ommegaDetailText("此选择将同时应用到共享 UID 的应用：","This also applies to apps sharing the UID: ")+group.join(", ")))return;
        const candidate=JSON.parse(JSON.stringify(base.store));for(const name of group){if(input.value)candidate.apps[name]=input.value;else delete candidate.apps[name];}
        const result=await ommegaSoterPolicy("soter-write",{expected:base.expected??null,legacy_revision:base.legacy_revision??null,store:candidate});
        if(!ommegaDetailCurrent(session)||document.getElementById("om-detail-soter-options")!==host)return;
        base=result;ommegaDetailMessage("om-detail-soter-status",ommegaDetailText("已保存；将用于新的 SOTER 调用。","Saved for new SOTER calls."));
      } catch(error) {
        if(ommegaDetailCurrent(session))ommegaDetailMessage("om-detail-soter-status",String(error.message||error),true);
      } finally {
        saving=false;
        if(ommegaDetailCurrent(session)&&document.getElementById("om-detail-soter-options")===host) {
          const selected=base.store.apps[pkg]||"";
          controls.forEach(i=>{i.checked=i.value===selected;i.disabled=i.value? !base.status[i.value]?.ready:!base.store.identities.length;});
        }
      }
    };
  });
}

let ommegaTargetSnapshot = undefined;
let ommegaTargetSnapshotGeneration = 0;
let ommegaDetail = null;
let ommegaDetailSession = 0;
let ommegaAppScopeSaving = false;
let ommegaCertificateCounts = null;
let ommegaSoterCounts = null;
let ommegaSoterEnabled = false;
let ommegaCountsBusy = false;
// "local" / "remote" as published by the daemon, or null while unknown. The
// per-app policy cards below only mean something with a relay in the path, so
// they are rendered with .om-relay-only and hidden by CSS in local mode.
let ommegaRelayMode = null;
// Monotonic read sequence: a slow older read must never overwrite the dataset
// or the shared mode after a newer read has already resolved.
let ommegaModeRead = 0;

async function ommegaRefreshRelayMode() {
  const request = ++ommegaModeRead;
  let mode = null;
  try {
    const result = await ommegaReadOnly('cat /data/misc/keystore/ommega/data/relay-mode 2>/dev/null');
    // Strict marker: an uppercase, concatenated or otherwise invalid value is
    // unknown, never a fallback to either mode.
    const text = Number(result?.errno) === 0 ? String(result.stdout || "").trim() : "";
    mode = text === "remote" ? "remote" : text === "local" ? "local" : null;
  } catch {
    mode = null;
  }
  if (request !== ommegaModeRead) return null;
  ommegaRelayMode = mode;
  if (typeof document !== "undefined" && document.body) {
    if (mode) document.body.dataset.omRelayMode = mode;
    else delete document.body.dataset.omRelayMode;
    if (mode) document.body.dataset.omPropertyMode = mode;
    else delete document.body.dataset.omPropertyMode;
  }
  return ommegaRelayMode;
}

function ommegaRelayOnly(card) {
  return String(card).replace('class="panel policy-card"', 'class="panel policy-card om-relay-only"');
}

function ommegaPropsRemote(card) {
  return String(card).replace('class="panel policy-card"', 'class="panel policy-card om-props-remote"');
}

function ommegaPropsLocal(card) {
  return String(card).replace('class="panel policy-card"', 'class="panel policy-card om-props-local"');
}

async function ommegaReadAppFile(path) {
  if (![OMMEGA_APP_TARGET, OMMEGA_TARGET_SECURITY, OMMEGA_SYSTEM_APPS, OMMEGA_LOCAL_KEYGEN].includes(path)) throw new Error("Unsupported app policy");
  const result = await ommegaReadOnly('if [ ! -e "' + path + '" ]; then printf "M:"; elif [ -f "' + path + '" ]; then printf "F:"; base64 < "' + path + '"; else exit 1; fi');
  if (Number(result.errno) !== 0) throw new Error(result.stderr || "Read failed");
  const encoded = String(result.stdout).replace(/\s/g, "");
  if (encoded === "M:") return null;
  if (!encoded.startsWith("F:")) throw new Error("Invalid policy response");
  return new TextDecoder("utf-8", {fatal:true, ignoreBOM:true})
    .decode(Uint8Array.from(atob(encoded.slice(2)), byte => byte.charCodeAt(0)));
}

function ommegaAppFileWriteCommand(path, expected, replacement) {
  if (![OMMEGA_APP_TARGET, OMMEGA_TARGET_SECURITY, OMMEGA_SYSTEM_APPS, OMMEGA_LOCAL_KEYGEN].includes(path) ||
      (expected !== null && typeof expected !== "string") || typeof replacement !== "string") throw new Error("Invalid policy write");
  const operation = path === OMMEGA_APP_TARGET ? "write-target" : path === OMMEGA_TARGET_SECURITY ? "write-target-security" : path === OMMEGA_LOCAL_KEYGEN ? "write-local-keygen" : "write-system-apps";
  const payload = ommegaSoterRemoteBase64(JSON.stringify({expected, replacement}));
  return ["set -e",
    'ommega_app_writer="/data/adb/modules/ommega/libs/arm64-v8a/ommega-auth-policy"',
    'if [ ! -x "$ommega_app_writer" ]; then ommega_app_writer="/data/adb/modules/ommega/libs/x86_64/ommega-auth-policy"; fi',
    '[ -x "$ommega_app_writer" ] || { echo "Policy writer unavailable; install the complete A module" >&2; exit 1; }',
    "printf '%s' '" + payload + "' | base64 -d | \"$ommega_app_writer\" " + operation].join("\n");
}

// The existing target-security format is intentionally narrow. Reject unknown
// TOML syntax before editing, so a newer or manually edited policy is not lost.
function ommegaEditSecurityPolicy(original, pkg, mode) {
  if (!ommegaAuthPackage(pkg) || (mode !== null && !["global_default", "strongbox", "tee"].includes(mode))) throw new Error("Invalid app mode");
  const input = original === null ? "version = 1\n\n[packages]\n" : original;
  const lines = input.split("\n"), modes = new Map();
  let section = -1, entry = -1, version = false, inPackages = false;
  for (let i = 0; i < lines.length; i++) {
    const line = lines[i].trim();
    if (!line || line.startsWith("#")) continue;
    if (line === "[packages]") {
      if (section !== -1) throw new Error("Duplicate packages section");
      section = i; inPackages = true; continue;
    }
    if (!inPackages) {
      if (!/^version\s*=\s*1\s*(?:#.*)?$/.test(line) || version) throw new Error("Unsupported security policy");
      version = true; continue;
    }
    const match = line.match(/^"([A-Za-z0-9_.]+)"\s*=\s*"(global_default|strongbox|tee)"\s*(?:#.*)?$/);
    if (!match || !ommegaAuthPackage(match[1]) || modes.has(match[1])) throw new Error("Unsupported security policy");
    modes.set(match[1], match[2]);
    if (match[1] === pkg) entry = i;
  }
  if (!version || section < 0) throw new Error("Incomplete security policy");
  if (mode === null) return {replacement:input, modes, changed:false};
  const old = modes.get(pkg) || "global_default";
  if (mode === old) return {replacement:input, modes, changed:false};
  const ending = input.includes("\r\n") ? "\r" : "";
  if (entry >= 0) lines.splice(entry, 1);
  if (mode === "global_default") modes.delete(pkg);
  else {
    lines.splice(section + 1, 0, '"' + pkg + '" = "' + mode + '"' + ending);
    modes.set(pkg, mode);
  }
  return {replacement:lines.join("\n"), modes, changed:true};
}

function ommegaScopePackages(contents) {
  return String(contents || "").split(/\r?\n/)
    .map(line => line.trim().replace(/[!?]+$/, ""))
    .filter(line => line && !line.startsWith("#") && !line.startsWith("["));
}

function ommegaEditAppScope(original, pkg, enabled) {
  if (!ommegaAuthPackage(pkg) || typeof enabled !== "boolean") throw new Error("Invalid app scope");
  const input = original || "", ending = input.includes("\r\n") ? "\r\n" : "\n";
  const lines = input.split(/\r?\n/);
  const matches = line => {
    const value = line.trim();
    return value && !value.startsWith("#") && !value.startsWith("[") && value.replace(/[!?]+$/, "").trim() === pkg;
  };
  const present = lines.some(matches);
  if (present === enabled) return {replacement:original, changed:false};
  if (!enabled) return {replacement:lines.filter(line => !matches(line)).join(ending), changed:true};
  if (lines.at(-1) === "") lines.pop();
  lines.push(pkg, "");
  return {replacement:lines.join(ending), changed:true};
}

function ommegaLocalTimingEnabled(contents, pkg) {
  if (typeof contents !== "string") return false;
  return String(contents).split(/\r?\n/).some(line => {
    const value = line.trim();
    return value && !value.startsWith("#") && value === pkg;
  });
}

function ommegaEditLocalKeygen(original, pkg, enabled) {
  if (!ommegaAuthPackage(pkg) || typeof enabled !== "boolean") throw new Error("Invalid local timing policy");
  const input = original || "", ending = input.includes("\r\n") ? "\r\n" : "\n";
  const lines = input.split(/\r?\n/);
  const matches = line => {
    const value = line.trim();
    return value && !value.startsWith("#") && value === pkg;
  };
  const present = lines.some(matches);
  if (present === enabled) return {replacement:original, changed:false};
  if (!enabled) return {replacement:lines.filter(line => !matches(line)).join(ending), changed:true};
  if (lines.at(-1) === "") lines.pop();
  lines.push(pkg, "");
  return {replacement:lines.join(ending), changed:true};
}

function ommegaDetailText(zh, en) { return ommegaUiLocalize(zh + " / " + en); }
const ommegaDetailGlyphs = {
  apps: '<rect x="3" y="3" width="8" height="8" rx="2.5"/><rect x="13" y="3" width="8" height="8" rx="2.5"/><rect x="3" y="13" width="8" height="8" rx="2.5"/><rect x="13" y="13" width="8" height="8" rx="2.5"/>',
  shield: '<path d="M12 2.8 19 5.5v5.7c0 4.4-2.6 7.8-7 10-4.4-2.2-7-5.6-7-10V5.5L12 2.8Z"/><path d="m9 12 2 2 4-4"/>',
  lock: '<rect x="4.5" y="10" width="15" height="11" rx="3"/><path d="M8 10V7a4 4 0 0 1 8 0v3m-4 4v3"/>',
  cpu: '<rect x="6" y="6" width="12" height="12" rx="3"/><path d="M9 9h6v6H9zM9 2v4m6-4v4M9 18v4m6-4v4M2 9h4m-4 6h4m12-6h4m-4 6h4"/>',
  back: '<path d="M20 12H4m7-7-7 7 7 7"/>'
};
function ommegaDetailIcon(name) {
  return '<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + (ommegaDetailGlyphs[name] || ommegaDetailGlyphs.shield) + '</svg>';
}
function ommegaDetailRow(title, description, input) {
  return '<label class="policy-row"><span class="toggle-copy"><strong>' + ommegaEsc(title) + '</strong><small>' + ommegaEsc(description) + '</small></span><span class="switch">' + input + '<span></span></span></label>';
}
function ommegaDetailCard(icon, title, description, body) {
  const note = description ? '<p>' + ommegaEsc(description) + '</p>' : '';
  return '<section class="panel policy-card"><div class="policy-heading"><span class="row-icon">' + ommegaDetailIcon(icon) + '</span><div><h2>' + ommegaEsc(title) + '</h2>' + note + '</div></div>' + body + '</section>';
}
function ommegaDetailRadio(group, value, title, description) {
  return ommegaDetailRow(title, description, '<input type="radio" name="' + group + '" value="' + value + '" disabled>');
}
function ommegaDetailMessage(id, value, error = false) {
  const element = document.getElementById(id);
  if (element) { element.textContent = value; element.classList.toggle("error", error); }
}
function ommegaDetailCurrent(session) { return ommegaDetail && ommegaDetail.session === session; }
function ommegaDetailControls(selector, disabled) {
  document.querySelectorAll("#om-app-detail " + selector).forEach(input => { input.disabled = disabled; });
}

function ommegaCertificateCount(value) {
  if (!value || typeof value !== "object" || !Number.isSafeInteger(value.count) || value.count <= 0 || typeof value.shared !== "boolean") return null;
  return {count:value.count, shared:value.shared};
}

function ommegaUpdateAppScope(card) {
  const box = card.querySelector("md-checkbox");
  if (!box || typeof box.checked !== "boolean") return;
  let hint = card.querySelector(":scope > .app-scope-hint");
  if (!hint) {
    hint = document.createElement("span");
    hint.className = "app-scope-hint";
    const checkbox = card.querySelector(":scope > md-checkbox");
    card.insertBefore(hint, checkbox);
  }
  const global = typeof ommegaGlobalScopeEnabled !== "undefined" && ommegaGlobalScopeEnabled;
  const enabled = Boolean(box.checked);
  const full = global
    ? ommegaDetailText("全局控制", "Global scope")
    : enabled ? ommegaDetailText("作用域已启用", "Scope enabled") : ommegaDetailText("作用域未启用", "Scope disabled");
  const label = global ? ommegaDetailText("全局", "Global") : enabled ? ommegaDetailText("已启用", "On") : ommegaDetailText("未启用", "Off");
  if (hint.textContent !== label) hint.textContent = label;
  hint.title = full;
  hint.classList.toggle("active", enabled && !global);
  if (!card.querySelector(":scope > .om-app-chevron")) {
    const chevron = document.createElement("span");
    chevron.className = "om-app-chevron";
    chevron.innerHTML = '<svg class="icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m9 5 7 7-7 7"/></svg>';
    card.append(chevron);
  }
}
function ommegaUpdateAppCount(card) {
  const name = card.querySelector(".app-name"), pkg = card.getAttribute("data-package");
  if (!name || !pkg) return;
  if (!card.dataset.omOriginalName) card.dataset.omOriginalName = name.textContent;
  const count = ommegaCertificateCount(ommegaCertificateCounts?.[pkg]);
  // The SOTER badge only exists while SOTER is switched on; a disabled device
  // would otherwise advertise counters that cannot grow.
  const soterCount = ommegaSoterEnabled && ommegaSoterCounts ? Number(ommegaSoterCounts[pkg]) : 0;
  const wantSoter = Number.isSafeInteger(soterCount) && soterCount > 0;
  const description = ommegaDetailText("打开应用设置", "Open app settings") + ": " + card.dataset.omOriginalName;

  // A card with nothing to show must not create and drop a container: this runs
  // from a mutation observer, and an empty group would mutate the list forever.
  let group = name.querySelector(".om-app-badges");
  if (!count && !wantSoter) {
    group?.remove();
    card.setAttribute("aria-label", description);
    ommegaUpdateAppScope(card);
    return;
  }
  // Both counters share one group so they stay together: a short name keeps
  // them on its line, a long one wraps the pair, never a single pill.
  if (!group) {
    group = document.createElement("span");
    group.className = "om-app-badges";
    name.appendChild(group);
  }
  let badge = group.querySelector(".om-cert-count");
  if (!count) { badge?.remove(); }
  else {
    if (!badge) { badge = document.createElement("span"); badge.className = "om-cert-count"; group.appendChild(badge); }
    const formatted = new Intl.NumberFormat().format(count.count);
    const label = count.shared
      ? ommegaDetailText("证书 " + formatted + " 次 · 共享 UID", "Certificates " + formatted + " · shared UID")
      : ommegaDetailText("证书 " + formatted + " 次", "Certificates " + formatted);
    if (badge.textContent !== label) badge.textContent = label;
    badge.title = count.shared
      ? ommegaDetailText("包含共享 UID 应用的成功远程证明调用", "Includes successful remote attestations from apps sharing this UID")
      : ommegaDetailText("成功的远程证明请求", "Successful remote attestation requests");
  }
  let soterBadge = group.querySelector(".om-soter-count");
  if (!wantSoter) { soterBadge?.remove(); }
  else {
    if (!soterBadge) { soterBadge = document.createElement("span"); soterBadge.className = "om-soter-count"; group.appendChild(soterBadge); }
    const formatted = new Intl.NumberFormat().format(soterCount);
    const label = ommegaDetailText("SOTER " + formatted + " 次", "SOTER " + formatted);
    if (soterBadge.textContent !== label) soterBadge.textContent = label;
    soterBadge.title = ommegaDetailText("该应用发起的 SOTER 请求次数", "SOTER requests from this application");
  }
  card.setAttribute("aria-label", count ? description + ", " + badge.title + ": " + count.count : description);
  ommegaUpdateAppScope(card);
}

// Sorting by the two counters the list already shows. The vendor list is a flat
// set of cards, so a stable reorder by count is enough; the original order is
// remembered once so clearing the sort restores it exactly.
let ommegaSortMode = null;
let ommegaSortOrigin = null;
let ommegaSortApplying = false;

function ommegaSortScore(card) {
  const pkg = card.getAttribute("data-package");
  if (ommegaSortMode === "soter") {
    const count = ommegaSoterEnabled ? Number(ommegaSoterCounts?.[pkg]) : 0;
    return Number.isSafeInteger(count) && count > 0 ? count : 0;
  }
  return ommegaCertificateCount(ommegaCertificateCounts?.[pkg])?.count || 0;
}

function ommegaApplySort() {
  const list = document.getElementById("apps-list");
  if (!list || ommegaSortApplying) return null;
  if (!ommegaSortMode && !ommegaSortOrigin) return null;
  // Each vendor card lives in its own .card-box. Reorder the row wrappers, not
  // the cards: otherwise their parents differ and search/row layout breaks.
  const rows = Array.from(list.children || []).flatMap(node => {
    const card = node.matches?.(".card[data-package]") ? node : node.querySelector?.(".card[data-package]");
    return card ? [{node, card, pkg:card.getAttribute("data-package")}] : [];
  });
  if (rows.length < 2) return ommegaSortMode;
  if (!ommegaSortOrigin) ommegaSortOrigin = new Map();
  for (const row of rows) {
    if (!ommegaSortOrigin.has(row.pkg)) ommegaSortOrigin.set(row.pkg, ommegaSortOrigin.size);
  }
  const ordered = [...rows].sort((a, b) => {
    const difference = ommegaSortMode ? ommegaSortScore(b.card) - ommegaSortScore(a.card) : 0;
    return difference || ommegaSortOrigin.get(a.pkg) - ommegaSortOrigin.get(b.pkg);
  });
  if (ordered.every((row, index) => row.node === rows[index].node)) return ommegaSortMode;
  ommegaSortApplying = true;
  try {
    for (const row of ordered) list.appendChild(row.node);
  } finally {
    ommegaSortApplying = false;
  }
  return ommegaSortMode;
}

// "cert" or "soter" sorts by that counter; anything else restores the original order.
function ommegaSetAppSort(mode) {
  ommegaSortMode = mode === "cert" || mode === "soter" ? mode : null;
  try { localStorage.setItem("ommega.app.sort", ommegaSortMode || ""); } catch (_) { /* private mode */ }
  ommegaApplySort();
  return ommegaSortMode;
}
// The modern shell owns the switches, so the hook has to be reachable from it.
// The host VM that evaluates the glue for tests has no window object.
if (typeof window !== "undefined") window.ommegaSetAppSort = ommegaSetAppSort;

try {
  const saved = localStorage.getItem("ommega.app.sort");
  if (saved === "cert" || saved === "soter") ommegaSortMode = saved;
} catch (_) { /* private mode */ }
document.addEventListener("ommega-apps-rendered", () => {
  // A fresh inventory supplies a new default order, including newly installed apps.
  ommegaSortOrigin = null;
  ommegaApplySort();
});

async function ommegaRefreshCertificateCounts() {
  if (ommegaCountsBusy || document.hidden || document.body.dataset.omView !== "apps") return;
  ommegaCountsBusy = true;
  try {
    const state = await ommegaCpuRead();
    ommegaCertificateCounts = state.attestation_counts && typeof state.attestation_counts === "object" && !Array.isArray(state.attestation_counts)
      ? state.attestation_counts : null;
  } catch (_) { ommegaCertificateCounts = null; }
  try {
    const soter = await ommegaSoterPolicy("soter-read");
    ommegaSoterEnabled = soter ? soter.enabled !== false : false;
    ommegaSoterCounts = soter && soter.counts && typeof soter.counts === "object" && !Array.isArray(soter.counts) ? soter.counts : null;
  } catch (_) { ommegaSoterEnabled = false; ommegaSoterCounts = null; }
  finally {
    ommegaCountsBusy = false;
    document.querySelectorAll("#apps-list .card[data-package]").forEach(ommegaUpdateAppCount);
    ommegaApplySort();
  }
}

async function ommegaDetailLoad(session, refreshScope = false) {
  const state = ommegaDetail;
  if (!state || state.session !== session || state.pending || ommegaAppScopeSaving || ommegaGlobalScopePending) return false;
  const revision = state.revision || 0, generation = ommegaTargetSnapshotGeneration;
  const load = state.load = (state.load || 0) + 1;
  // Local and remote property policy are strictly isolated: resolve the daemon
  // mode first, then read only the active config family. A dormant config
  // failure must never break the active mode, and an unknown mode reads neither.
  const propertyMode = await ommegaRefreshRelayMode();
  if (!ommegaDetailCurrent(session) || state.load !== load) return false;
  const reads = [ommegaReadAppFile(OMMEGA_TARGET_SECURITY), ommegaAuthRead(),
    propertyMode === "remote" ? ommegaCpuRead() : Promise.resolve(null),
    ommegaReadAppFile(OMMEGA_LOCAL_KEYGEN)];
  reads.push(
    refreshScope ? ommegaReadAppFile(OMMEGA_APP_TARGET) : Promise.resolve(null),
    refreshScope ? ommegaReadOnly('base64 < "' + OMMEGA_SCOPE_CONFIG + '"') : Promise.resolve(null),
    propertyMode === "local" ? ommegaLocalPropsRead() : Promise.resolve(null));
  const results = await Promise.allSettled(reads);
  // A same-session save can start and finish before these reads return. Its
  // revision, not just its pending flag, protects the confirmed new values.
  if (!ommegaDetailCurrent(session) || state.load !== load || state.pending || (state.revision || 0) !== revision ||
      ommegaAppScopeSaving || ommegaGlobalScopePending || generation !== ommegaTargetSnapshotGeneration ||
      propertyMode !== ommegaRelayMode) return false;
  let ok = true;
  const failed = (id, error, controls) => {
    ok = false;
    ommegaDetailMessage(id, String(error?.message || error), true);
    if (controls) ommegaDetailControls(controls, true);
  };
  const [security, auth, cpu, localTiming, target, injector, localProps] = results;
  try {
    if (security.status !== "fulfilled") throw security.reason;
    const policy = ommegaEditSecurityPolicy(security.value, state.pkg, null);
    const mode = policy.modes.get(state.pkg) || "global_default";
    document.querySelector('#om-app-detail input[name="om-app-mode"][value="' + mode + '"]').checked = true;
    ommegaDetailControls('input[name="om-app-mode"]', false);
    ommegaDetailMessage("om-detail-mode-status", "");
  } catch (error) { failed("om-detail-mode-status", error, 'input[name="om-app-mode"]'); }
  try {
    if (auth.status !== "fulfilled") throw auth.reason;
    const mode = auth.value.config.apps[state.pkg] || "inherit";
    const input = document.querySelector('#om-app-detail input[name="om-app-auth"][value="' + mode + '"]');
    if (!input) throw new Error("Invalid app authentication policy");
    input.checked = true;
    ommegaDetailControls('input[name="om-app-auth"]', false);
    ommegaDetailMessage("om-detail-auth-status", mode === "inherit"
      ? ommegaDetailText("当前全局策略", "Current global policy") + ": " + ommegaAuthModeName(auth.value.config.default)
      : "");
  } catch (error) { failed("om-detail-auth-status", error, 'input[name="om-app-auth"]'); }
  try {
    const box = document.getElementById("om-detail-local-timing");
    if (box) {
      if (localTiming?.status !== "fulfilled") throw localTiming?.reason || new Error("Local timing policy unavailable");
      box.checked = ommegaLocalTimingEnabled(localTiming.value, state.pkg);
      box.disabled = false;
      ommegaDetailMessage("om-detail-local-timing-status", box.checked
        ? ommegaDetailText("已启用：本地 keygen 只补到远程差值约 85ms；仅用于时序检测器。", "Enabled: local keygen is padded only to keep the remote-local delta near 85ms; for timing detectors only.")
        : ommegaDetailText("默认关闭；仅有时序要求的检测器建议启用。", "Off by default; enable only for timing-sensitive detectors."));
    }
  } catch (error) {
    failed("om-detail-local-timing-status", error);
    const box = document.getElementById("om-detail-local-timing");
    if (box) box.disabled = true;
  }
  if (propertyMode === "remote") try {
    if (cpu.status !== "fulfilled") throw cpu.reason;
    const box = document.getElementById("om-detail-cpu");
    box.checked = cpu.value.config.enabled && cpu.value.config.packages.includes(state.pkg);
    box.disabled = false;
    const needsGlobalSettings = !cpu.value.config.enabled && cpu.value.config.packages.some(pkg => pkg !== state.pkg);
    document.getElementById("om-detail-cpu-settings").hidden = !needsGlobalSettings;
    ommegaDetailMessage("om-detail-cpu-status", cpu.value.config.enabled
      ? ommegaDetailText("需要启用 Zygisk，保存后重新打开应用。", "Requires Zygisk; reopen the app after saving.")
      : ommegaDetailText("属性功能当前关闭。", "The property feature is currently off."));
  } catch (error) { failed("om-detail-cpu-status", error); document.getElementById("om-detail-cpu").disabled = true; }
  if (propertyMode === "local") try {
    if (localProps.status !== "fulfilled") throw localProps.reason;
    const box = document.getElementById("om-detail-local-props");
    if (box) {
      const read = localProps.value;
      const checked = read.config.enabled && read.config.packages.includes(state.pkg);
      const manufacturer = read.profile?.manufacturer || "";
      const unavailable = !manufacturer || read.standalone_active;
      box.checked = checked;
      box.disabled = unavailable && !checked;
      const needsGlobalSettings = !read.config.enabled && read.config.packages.some(pkg => pkg !== state.pkg);
      document.getElementById("om-detail-local-props-settings").hidden = !needsGlobalSettings;
      const localPropsNote = manufacturer && !read.standalone_active
        ? " · " + ommegaDetailText(read.config.enabled
          ? "需要启用 Zygisk，保存后重新打开应用。"
          : "设备属性功能当前关闭。", read.config.enabled
          ? "Requires Zygisk; reopen the app after saving."
          : "The device property feature is currently off.")
        : "";
      ommegaDetailMessage("om-detail-local-props-status", manufacturer
        ? ommegaDetailText("制造商", "Manufacturer") + ": " + manufacturer + " (" + read.profile.source + ")" + (read.standalone_active ? " · " + ommegaDetailText("独立 MaskCPU 仍已启用", "standalone MaskCPU is active") : "") + localPropsNote
        : ommegaDetailText("Keybox 中没有可用的制造商信息。", "No manufacturer information is available in the keybox."));
    }
  } catch (error) {
    // This parallel local-only card is absent in relay-mode and older WebUI
    // shells. Report its own state honestly without failing unrelated policy
    // reads that share the detail refresh.
    ommegaDetailMessage("om-detail-local-props-status", String(error?.message || error), true);
    const box = document.getElementById("om-detail-local-props");
    if (box) box.disabled = true;
  }
  if (refreshScope) {
    const input = document.getElementById("om-detail-scope");
    try {
      if (target.status !== "fulfilled") throw target.reason;
      if (injector.status !== "fulfilled") throw injector.reason;
      if (Number(injector.value.errno) !== 0) throw new Error(injector.value.stderr || "Could not read global scope");
      const bytes = Uint8Array.from(atob(String(injector.value.stdout).replace(/\s/g, "")), byte => byte.charCodeAt(0));
      const scope = ommegaScopeSetting(new TextDecoder("utf-8", {fatal:true, ignoreBOM:true}).decode(bytes));
      ommegaGlobalScopeEnabled = scope.global; ommegaGlobalScopeKnown = true; ommegaGlobalScopeMessage = ""; ommegaScopeSync();
      // Global scope does not consume target.txt; a target edit made while it
      // is enabled must not block the detail page or its other policies.
      const dirty = !scope.global && ommegaAppsHaveChanges();
      const changed = !scope.global && target.value !== ommegaTargetSnapshot;
      // A detail read never rebases the list's saved selection or CAS snapshot.
      // Display a retained draft, or the freshly read saved value, explicitly.
      if (!dirty) input.checked = scope.global || ommegaScopePackages(target.value || "").includes(state.pkg);
      input.disabled = scope.global || dirty || changed;
      if (dirty || changed) {
        ommegaDetailMessage("om-detail-scope-status", dirty
          ? ommegaDetailText("应用列表尚未稳定，请刷新后重试。", "The app list is not settled; refresh and retry.")
          : ommegaDetailText("已读取保存的作用域；列表已变更，请先返回应用列表刷新。", "Saved scope was read; the list changed. Return to the app list and refresh first."), changed);
        if (changed) ok = false;
      } else ommegaDetailMessage("om-detail-scope-status", scope.global
        ? ommegaDetailText("全局作用域已开启，单独设置暂不生效。", "Global scope is enabled; individual scope is paused.") : "");
    } catch (error) { input.disabled = true; failed("om-detail-scope-status", error); }
  }
  return ok;
}

async function ommegaDetailSaveMode(input) {
  const state = ommegaDetail;
  if (!state || !input.checked) return;
  state.revision = (state.revision || 0) + 1;
  state.pending = (state.pending || 0) + 1;
  const session = state.session, mode = input.value;
  let readable = true;
  ommegaDetailControls('input[name="om-app-mode"]', true);
  ommegaDetailMessage("om-detail-mode-status", ommegaDetailText("正在保存…", "Saving…"));
  try {
    const original = await ommegaReadAppFile(OMMEGA_TARGET_SECURITY);
    const edited = ommegaEditSecurityPolicy(original, state.pkg, mode);
    if (edited.changed) {
      const response = await _(ommegaAppFileWriteCommand(OMMEGA_TARGET_SECURITY, original, edited.replacement));
      if (Number(response.errno) !== 0) throw new Error(response.stderr || "Save failed");
      const saved = await ommegaReadAppFile(OMMEGA_TARGET_SECURITY);
      if (saved !== edited.replacement) throw new Error("Mode readback did not match");
    }
    ommegaTargetModes = edited.modes;
    if (ommegaAppsBaseline !== null) {
      const baseline = JSON.parse(ommegaAppsBaseline);
      for (const pair of baseline) if (pair[0] === state.pkg) pair[1] = mode;
      ommegaAppsBaseline = JSON.stringify(baseline);
    }
    if (ommegaDetailCurrent(session)) ommegaDetailMessage("om-detail-mode-status", ommegaDetailText("已保存。", "Saved."));
  } catch (error) {
    if (ommegaDetailCurrent(session)) {
      ommegaDetailMessage("om-detail-mode-status", ommegaDetailText("保存失败", "Save failed") + ": " + error.message, true);
      try {
        const original = await ommegaReadAppFile(OMMEGA_TARGET_SECURITY);
        const modeNow = ommegaEditSecurityPolicy(original, state.pkg, null).modes.get(state.pkg) || "global_default";
        if (ommegaDetailCurrent(session)) document.querySelector('#om-app-detail input[name="om-app-mode"][value="' + modeNow + '"]').checked = true;
      } catch (_) { readable = false; }
    }
  } finally {
    state.pending--;
    if (ommegaDetailCurrent(session)) ommegaDetailControls('input[name="om-app-mode"]', !readable);
  }
}

async function ommegaDetailSaveScope(input) {
  const state = ommegaDetail;
  if (!state || ommegaAppScopeSaving) return;
  state.revision = (state.revision || 0) + 1;
  state.pending = (state.pending || 0) + 1;
  const session = state.session, requested = input.checked;
  let readable = true;
  input.disabled = true; ommegaAppScopeSaving = true;
  ++ommegaTargetSnapshotGeneration;
  ommegaDetailMessage("om-detail-scope-status", ommegaDetailText("正在保存…", "Saving…"));
  try {
    await ommegaScopeRead();
    ommegaScopeSync();
    if (ommegaGlobalScopeEnabled) throw new Error(ommegaDetailText("全局作用域已开启", "Global scope is enabled"));
    if (ommegaTargetSnapshot === undefined) throw new Error(ommegaDetailText("请刷新应用列表后重试", "Refresh the app list and retry"));
    const original = await ommegaReadAppFile(OMMEGA_APP_TARGET);
    if (original !== ommegaTargetSnapshot) throw new Error(ommegaDetailText("作用域已变更，请刷新后重试", "Scope changed; refresh and retry"));
    const edited = ommegaEditAppScope(original, state.pkg, requested);
    if (edited.changed) {
      const response = await _(ommegaAppFileWriteCommand(OMMEGA_APP_TARGET, original, edited.replacement));
      if (Number(response.errno) !== 0) throw new Error(response.stderr || "Save failed");
      const saved = await ommegaReadAppFile(OMMEGA_APP_TARGET);
      if (saved !== edited.replacement) throw new Error("Scope readback did not match");
      ommegaTargetSnapshot = saved;
      Qe = ommegaScopePackages(saved || "");
      ommegaAppsBaseline = ommegaAppSettingsSnapshot(Qe);
    }
    state.box.checked = requested; state.card.classList.toggle("selected", requested); Di();
    ommegaUpdateAppScope(state.card);
    if (ommegaDetailCurrent(session)) ommegaDetailMessage("om-detail-scope-status", ommegaDetailText("已保存。", "Saved."));
  } catch (error) {
    if (ommegaDetailCurrent(session)) {
      ommegaDetailMessage("om-detail-scope-status", ommegaDetailText("保存失败", "Save failed") + ": " + error.message, true);
      try {
        const actual = await ommegaReadAppFile(OMMEGA_APP_TARGET);
        if (actual !== ommegaTargetSnapshot) ommegaTargetSnapshot = undefined;
        if (ommegaDetailCurrent(session)) {
          input.checked = ommegaGlobalScopeEnabled || ommegaScopePackages(actual || "").includes(state.pkg);
          state.box.checked = input.checked;
          state.card.classList.toggle("selected", input.checked);
          Di();
          ommegaUpdateAppScope(state.card);
        }
      } catch (_) { readable = false; }
    }
  } finally {
    state.pending--;
    ommegaAppScopeSaving = false;
    if (ommegaDetailCurrent(session)) input.disabled = !readable || ommegaGlobalScopeEnabled;
  }
}

async function ommegaDetailSaveAuth(input) {
  const state = ommegaDetail;
  if (!state || !input.checked) return;
  state.revision = (state.revision || 0) + 1;
  state.pending = (state.pending || 0) + 1;
  const session = state.session;
  let readable = true;
  ommegaDetailControls('input[name="om-app-auth"]', true);
  try {
    const read = await ommegaAuthRead();
    const apps = {...read.config.apps};
    if (input.value === "inherit") delete apps[state.pkg];
    else apps[state.pkg] = input.value;
    await ommegaAuthCommit(read.contents, {...read.config, apps});
    if (ommegaDetailCurrent(session)) ommegaDetailMessage("om-detail-auth-status", ommegaDetailText("已保存，对新建密钥生效。", "Saved for newly created keys."));
  } catch (error) {
    if (ommegaDetailCurrent(session)) {
      ommegaDetailMessage("om-detail-auth-status", ommegaDetailText("保存失败", "Save failed") + ": " + error.message, true);
      try {
        const read = await ommegaAuthRead();
        const actual = read.config.apps[state.pkg] || "inherit";
        if (ommegaDetailCurrent(session)) document.querySelector('#om-app-detail input[name="om-app-auth"][value="' + actual + '"]').checked = true;
      } catch (_) { readable = false; }
    }
  } finally {
    state.pending--;
    if (ommegaDetailCurrent(session)) ommegaDetailControls('input[name="om-app-auth"]', !readable);
  }
}

async function ommegaDetailSaveLocalTiming(box) {
  const state = ommegaDetail;
  if (!state) return;
  state.revision = (state.revision || 0) + 1;
  state.pending = (state.pending || 0) + 1;
  const session = state.session, requested = box.checked;
  let readable = true;
  box.disabled = true;
  ommegaDetailMessage("om-detail-local-timing-status", ommegaDetailText("正在保存…", "Saving…"));
  try {
    const original = await ommegaReadAppFile(OMMEGA_LOCAL_KEYGEN);
    const edited = ommegaEditLocalKeygen(original, state.pkg, requested);
    if (edited.changed) {
      const result = await _(ommegaAppFileWriteCommand(OMMEGA_LOCAL_KEYGEN, original, edited.replacement));
      if (Number(result.errno) !== 0) throw new Error(result.stderr || "Save failed");
      if (await ommegaReadAppFile(OMMEGA_LOCAL_KEYGEN) !== edited.replacement) throw new Error("Readback did not match");
    }
    if (ommegaDetailCurrent(session)) ommegaDetailMessage("om-detail-local-timing-status", requested
      ? ommegaDetailText("已启用：本地 keygen 只补到远程差值约 85ms；仅用于时序检测器。", "Enabled: local keygen is padded only to keep the remote-local delta near 85ms; for timing detectors only.")
      : ommegaDetailText("已关闭。", "Disabled."));
  } catch (error) {
    if (ommegaDetailCurrent(session)) {
      ommegaDetailMessage("om-detail-local-timing-status", ommegaDetailText("保存失败", "Save failed") + ": " + error.message, true);
      try {
        const actual = await ommegaReadAppFile(OMMEGA_LOCAL_KEYGEN);
        if (ommegaDetailCurrent(session)) box.checked = ommegaLocalTimingEnabled(actual, state.pkg);
      } catch (_) { readable = false; }
    }
  } finally {
    state.pending--;
    if (ommegaDetailCurrent(session)) ommegaDetailControls("#om-detail-local-timing", !readable);
  }
}

async function ommegaDetailSaveCpu(box) {
  const state = ommegaDetail;
  if (!state) return;
  state.revision = (state.revision || 0) + 1;
  state.pending = (state.pending || 0) + 1;
  const session = state.session, requested = box.checked;
  let readable = true;
  box.disabled = true;
  try {
    const read = await ommegaCpuRead();
    const packages = new Set(read.config.packages);
    if (requested) {
      const props = read.profile?.properties;
      const ready = props && ["ro.product.brand", "ro.product.device", "ro.product.name", "ro.product.manufacturer", "ro.product.model", "ro.soc.model"]
        .every(key => typeof props[key] === "string" && props[key]);
      if (!ready || read.standalone_active) throw new Error(ommegaDetailText("B 端属性不可用或独立模块仍在运行", "B properties unavailable or standalone module active"));
      if (!read.config.enabled && [...packages].some(pkg => pkg !== state.pkg)) throw new Error(ommegaDetailText("已有其他保存的应用，请先在 CPU 总设置中启用", "Other apps are saved; enable the CPU feature in its global settings first"));
      packages.add(state.pkg);
    } else packages.delete(state.pkg);
    const config = {enabled:requested || read.config.enabled, packages:[...packages]};
    const response = await _(ommegaCpuCommand("write", {expected:read.original, replacement:ommegaCpuText(config)}));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Save failed");
    const saved = await ommegaCpuRead();
    if (ommegaCpuText(saved.config) !== ommegaCpuText(config)) throw new Error("CPU scope readback did not match");
    if (ommegaDetailCurrent(session)) {
      box.checked = saved.config.enabled && saved.config.packages.includes(state.pkg);
      ommegaDetailMessage("om-detail-cpu-status", ommegaDetailText("已保存，请重新打开应用。", "Saved. Reopen the app."));
    }
  } catch (error) {
    if (ommegaDetailCurrent(session)) {
      ommegaDetailMessage("om-detail-cpu-status", ommegaDetailText("保存失败", "Save failed") + ": " + error.message, true);
      try { const read = await ommegaCpuRead(); if (ommegaDetailCurrent(session)) box.checked = read.config.enabled && read.config.packages.includes(state.pkg); }
      catch (_) { readable = false; }
    }
  } finally {
    state.pending--;
    if (ommegaDetailCurrent(session)) box.disabled = !readable;
  }
}

async function ommegaDetailSaveLocalProps(box) {
  const state = ommegaDetail;
  if (!state) return;
  state.revision = (state.revision || 0) + 1;
  state.pending = (state.pending || 0) + 1;
  const session = state.session, requested = box.checked;
  let readable = true;
  box.disabled = true;
  try {
    const read = await ommegaLocalPropsRead();
    const packages = new Set(read.config.packages);
    if (requested) {
      const ready = !!read.profile?.manufacturer;
      if (!ready || read.standalone_active) throw new Error(ommegaDetailText("Keybox 制造商不可用或独立模块仍在运行", "Keybox manufacturer unavailable or standalone module active"));
      if (!read.config.enabled && [...packages].some(pkg => pkg !== state.pkg)) throw new Error(ommegaDetailText("已有其他保存的应用，请先在设备属性总设置中启用", "Other apps are saved; enable device properties in global settings first"));
      packages.add(state.pkg);
    } else packages.delete(state.pkg);
    const config = {enabled:requested || read.config.enabled, packages:[...packages]};
    const response = await _(ommegaLocalPropsCommand("local-write", {expected:read.original, replacement:ommegaCpuText(config)}));
    if (Number(response.errno) !== 0) throw new Error(response.stderr || "Save failed");
    const saved = await ommegaLocalPropsRead();
    if (ommegaCpuText(saved.config) !== ommegaCpuText(config)) throw new Error("Device property scope readback did not match");
    if (ommegaDetailCurrent(session)) {
      box.checked = saved.config.enabled && saved.config.packages.includes(state.pkg);
      ommegaDetailMessage("om-detail-local-props-status", ommegaDetailText("已保存，请重新打开应用。", "Saved. Reopen the app."));
    }
  } catch (error) {
    if (ommegaDetailCurrent(session)) {
      ommegaDetailMessage("om-detail-local-props-status", ommegaDetailText("保存失败", "Save failed") + ": " + error.message, true);
      try { const read = await ommegaLocalPropsRead(); if (ommegaDetailCurrent(session)) box.checked = read.config.enabled && read.config.packages.includes(state.pkg); }
      catch (_) { readable = false; }
    }
  } finally {
    state.pending--;
    if (ommegaDetailCurrent(session)) box.disabled = !readable;
  }
}

// The system-app dialog only controls which system apps are visible in the app
// list. Scope stays an explicit per-app switch, so this writer never touches
// target.txt.
async function ommegaWriteSystemApp(pkg, include) {
  if (!ommegaAuthPackage(pkg) || typeof include !== "boolean") throw new Error("Invalid package");
  if (ommegaAppScopeSaving || ommegaGlobalScopePending) throw new Error("Another scope change is in progress");
  ommegaAppScopeSaving = true;
  ++ommegaTargetSnapshotGeneration;
  try {
    if (include) {
      const found = await _("pm list packages -s " + pkg);
      if (Number(found.errno) !== 0 || !String(found.stdout).split(/\r?\n/).some(line => line.trim() === "package:" + pkg))
        throw new Error(ommegaDetailText("未找到系统应用", "System app not found"));
    }
    const original = await ommegaReadAppFile(OMMEGA_SYSTEM_APPS);
    const edited = ommegaEditAppScope(original, pkg, include);
    if (!edited.changed) return;
    const result = await _(ommegaAppFileWriteCommand(OMMEGA_SYSTEM_APPS, original, edited.replacement));
    if (Number(result.errno) !== 0) throw new Error(result.stderr || "Save failed");
    if (await ommegaReadAppFile(OMMEGA_SYSTEM_APPS) !== edited.replacement) throw new Error("Readback did not match");
  } finally {
    ommegaAppScopeSaving = false;
  }
}

function ommegaInstallSystemAppWriters() {
  const dialog = document.getElementById("add-system-app-dialog");
  const add = document.getElementById("add-system-app-button");
  if (!dialog || !add || dialog.dataset.omSafeWriter) return;
  dialog.dataset.omSafeWriter = "true";
  const run = async (pkg, include, control) => {
    control.disabled = true;
    try {
      await ommegaWriteSystemApp(pkg, include);
      if (include) document.getElementById("system-app-input").value = "";
      dialog.close();
      await qt();
    } catch (error) {
      console.error("Could not update system app:", error);
      Me(ommegaDetailText("保存失败", "Save failed") + ": " + error.message);
    } finally { control.disabled = false; }
  };
  add.onclick = () => run(document.getElementById("system-app-input").value.trim(), true, add);
  dialog.addEventListener("click", event => {
    const remove = event.target.closest?.(".remove-system-app-button");
    if (!remove) return;
    event.preventDefault(); event.stopImmediatePropagation();
    const pkg = remove.closest(".system-app-item")?.querySelector("span")?.textContent.trim();
    run(pkg, false, remove);
  }, true);
}

if (typeof Ms === "function") {
  const ommegaBaseSystemApps = Ms;
  Ms = async function () {
    await ommegaBaseSystemApps();
    ommegaInstallSystemAppWriters();
  };
}

function ommegaCloseAppDetail() {
  if (!ommegaDetail) return;
  const previous = ommegaDetail;
  ommegaDetail = null; ++ommegaDetailSession;
  document.body.removeAttribute("data-om-app-detail");
  const detail = document.getElementById("om-app-detail");
  if (detail) { detail.hidden = true; detail.innerHTML = ""; }
  ommegaSetPageScrollTop(previous.scrollY);
  previous.card?.focus({preventScroll:true});
}

// The A page scrolls inside body (a-modern.css): the WebView root never
// scrolls, so Android's overscroll stretch never distorts the fixed dock.
// Where body is not a scroller, the window is the page scroller.
function ommegaPageScroller() {
  const body = typeof document !== "undefined" ? document.body : null;
  if (body && typeof getComputedStyle === "function" && /auto|scroll/.test(getComputedStyle(body).overflowY)) return body;
  return null;
}
function ommegaPageScrollTop() { const scroller = ommegaPageScroller(); return scroller ? scroller.scrollTop : window.scrollY; }
function ommegaSetPageScrollTop(y) { const scroller = ommegaPageScroller(); if (scroller) scroller.scrollTop = y; else window.scrollTo(0, y); }

function ommegaOpenAppDetail(card) {
  const pkg = card.getAttribute("data-package"), box = card.querySelector("md-checkbox");
  if (!ommegaAuthPackage(pkg) || !box || !ommegaGlobalScopeKnown || ommegaGlobalScopePending) return;
  // Refresh before building the page so a local device never paints the
  // relay-only cards; the value only drives CSS, so a late answer is still safe.
  void ommegaRefreshRelayMode();
  const session = ++ommegaDetailSession;
  const name = card.dataset.omOriginalName || card.querySelector(".app-name")?.textContent || pkg;
  ommegaDetail = {pkg, card, box, session, scrollY:ommegaPageScrollTop()};
  const detail = document.getElementById("om-app-detail");
  detail.innerHTML = '<button type="button" class="back-button" id="om-detail-back">' + ommegaDetailIcon('back') + '<span>' + ommegaDetailText("返回应用列表", "Back to apps") + '</span></button>' +
    '<div class="app-detail-heading"><span class="app-symbol app-symbol-large" id="om-detail-icon"></span><div><span class="section-kicker">APPLICATION</span><h1 tabindex="-1">' + ommegaEsc(name) + '</h1><p>' + ommegaEsc(pkg) + '</p></div></div>' +
    '<div class="app-policy-stack">' +
    ommegaDetailCard('apps', ommegaDetailText("作用域", "Scope"), '',
      ommegaDetailRow(ommegaDetailText("启用作用域", "Enable scope"), ommegaGlobalScopeEnabled
        ? ommegaDetailText("全局作用域已开启，单独设置暂不生效。", "Individual scope is paused while global scope is enabled.")
        : ommegaDetailText("控制此应用是否纳入作用域。", "Choose whether this app is in scope."),
        '<input id="om-detail-scope" type="checkbox" role="switch" ' + ((ommegaGlobalScopeEnabled || box.checked) ? 'checked ' : '') + (ommegaGlobalScopeEnabled ? 'disabled' : '') + '>') +
      '<p class="om-detail-status" id="om-detail-scope-status" role="status"></p>') +
    ommegaDetailCard('shield', ommegaDetailText("接管模式", "Takeover mode"), ommegaDetailText("选择一项", "Choose one"),
      (ommegaDetailRadio("om-app-mode", "global_default", ommegaDetailText("全局默认", "Global default"), ommegaDetailText("跟随全局接管模式。", "Follow the global mode.")) +
      ommegaDetailRadio("om-app-mode", "strongbox", "StrongBox", ommegaDetailText("为此应用选择 StrongBox。", "Use StrongBox for this app.")) +
      ommegaDetailRadio("om-app-mode", "tee", "TEE", ommegaDetailText("为此应用选择 TEE。", "Use TEE for this app."))) +
      '<p class="om-detail-status" id="om-detail-mode-status" role="status"></p>') +
    ommegaRelayOnly(ommegaDetailCard('lock', ommegaDetailText("认证签名策略", "Authentication signing"), ommegaDetailText("仅影响符合条件的新建密钥。", "Only affects eligible new keys."),
      (ommegaDetailRadio("om-app-auth", "inherit", ommegaDetailText("继承全局", "Use global default"), ommegaDetailText("跟随全局认证签名策略，默认自动。", "Follow the global signing policy, which defaults to Auto.")) +
      ommegaDetailRadio("om-app-auth", "auto", ommegaDetailText("自动", "Auto"), ommegaDetailText("已知认证检测探针保留认证要求，其余符合条件的请求使用支付兼容。", "Preserve known authentication probes; use payment compatibility for other eligible requests.")) +
      ommegaDetailRadio("om-app-auth", "compatibility", ommegaDetailText("支付兼容", "Payment compatibility"), ommegaDetailText("在 A 端验证认证并签名，使用本地 keybox 签发证书。", "Authenticate and sign on A; issue the certificate with its local keybox.")) +
      ommegaDetailRadio("om-app-auth", "preserve", ommegaDetailText("保持认证要求", "Preserve authentication"), ommegaDetailText("在 B 端保留认证要求并签名。", "Keep the authentication requirements and sign on B."))) +
      '<p class="om-detail-status" id="om-detail-auth-status" role="status"></p>')) +
    ommegaDetailCard('shield', ommegaDetailText("SOTER 身份", "SOTER identity"), ommegaDetailText("选择一项", "Choose one"),
      '<div id="om-detail-soter-options"><p class="om-detail-status">' + ommegaDetailText("正在读取身份…", "Reading identities…") + '</p></div>' +
      '<p class="om-detail-status" id="om-detail-soter-status" role="status"></p>') +
    ommegaRelayOnly(ommegaDetailCard('cpu', ommegaDetailText("本地 keygen 时序整形（EWMA）", "Local keygen timing (EWMA)"), ommegaDetailText("仅用于有时序要求的检测器；日常不推荐开启。", "For timing-sensitive detectors only; not recommended for daily use."),
      ommegaDetailRow(ommegaDetailText("启用 EWMA 补时", "Enable EWMA equalization"), ommegaDetailText("将本应用远程-本地差值维持在约 85ms 内，尽量减少本地补时；默认关闭。", "Keep the remote-local delta near 85ms with minimal local padding; off by default."), '<input id="om-detail-local-timing" type="checkbox" role="switch">') +
      '<p class="om-detail-status" id="om-detail-local-timing-status" role="status"></p>')) +
    ommegaPropsRemote(ommegaDetailCard('cpu', 'CPU ' + ommegaDetailText("与设备属性", "and device properties"), '',
      ommegaDetailRow(ommegaDetailText("启用", "Enable"), ommegaDetailText("为此应用启用 CPU 与设备属性策略。", "Enable the property view for this app."), '<input id="om-detail-cpu" type="checkbox" role="switch" disabled>') +
      '<p class="om-detail-status" id="om-detail-cpu-status" role="status"></p><div class="form-actions"><button type="button" id="om-detail-cpu-settings" class="secondary-button" hidden>' + ommegaDetailText("CPU 总设置", "CPU feature settings") + '</button></div>')) +
    ommegaPropsLocal(ommegaDetailCard('cpu', ommegaDetailText("设备属性", "Device properties"), '',
      ommegaDetailRow(ommegaDetailText("启用", "Enable"), ommegaDetailText("为此应用启用本机设备属性策略。", "Enable the local device property view for this app."), '<input id="om-detail-local-props" type="checkbox" role="switch" disabled>') +
      '<p class="om-detail-status" id="om-detail-local-props-status" role="status"></p><div class="form-actions"><button type="button" id="om-detail-local-props-settings" class="secondary-button" hidden>' + ommegaDetailText("设备属性总设置", "Device property settings") + '</button></div>')) + '</div>';
  const icon = card.querySelector(".app-icon")?.cloneNode(true);
  if (icon?.getAttribute("src")) { icon.removeAttribute("id"); icon.alt = ""; document.getElementById("om-detail-icon").appendChild(icon); }
  else document.getElementById("om-detail-icon").textContent = name.slice(0, 1).toUpperCase();
  detail.hidden = false; document.body.dataset.omAppDetail = "open";
  history.pushState({...history.state, omAppDetail:pkg}, "");
  ommegaSetPageScrollTop(0); detail.querySelector("h1")?.focus({preventScroll:true});
  document.getElementById("om-detail-back").onclick = () => history.back();
  document.getElementById("om-detail-scope").onchange = event => ommegaDetailSaveScope(event.target);
  detail.querySelectorAll('input[name="om-app-mode"]').forEach(input => input.onchange = () => ommegaDetailSaveMode(input));
  detail.querySelectorAll('input[name="om-app-auth"]').forEach(input => input.onchange = () => ommegaDetailSaveAuth(input));
  const localTiming = document.getElementById("om-detail-local-timing");
  if (localTiming) localTiming.onchange = event => ommegaDetailSaveLocalTiming(event.target);
  document.getElementById("om-detail-cpu").onchange = event => ommegaDetailSaveCpu(event.target);
  const localPropsBox = document.getElementById("om-detail-local-props");
  if (localPropsBox) localPropsBox.onchange = event => ommegaDetailSaveLocalProps(event.target);
  ommegaLoadSoterOptions(pkg, session);
  document.getElementById("om-detail-cpu-settings").onclick = () => {
    for (const id of ["ommega-cpu-policy-dialog", "ommega-cpu-app-dialog"]) {
      const dialog = document.getElementById(id); if (dialog && dialog.parentNode !== document.body) document.body.appendChild(dialog);
    }
    document.getElementById("ommega-cpu-policy-dialog")?.addEventListener("close", () => { if (ommegaDetailCurrent(session)) ommegaDetailLoad(session); }, {once:true});
    ommegaCpuOpenPolicy();
  };
  const localPropsSettings = document.getElementById("om-detail-local-props-settings");
  if (localPropsSettings) localPropsSettings.onclick = () => {
    for (const id of ["ommega-local-props-policy-dialog", "ommega-local-props-app-dialog"]) {
      const dialog = document.getElementById(id); if (dialog && dialog.parentNode !== document.body) document.body.appendChild(dialog);
    }
    document.getElementById("ommega-local-props-policy-dialog")?.addEventListener("close", () => { if (ommegaDetailCurrent(session)) ommegaDetailLoad(session); }, {once:true});
    ommegaLocalPropsOpenPolicy();
  };
  ommegaDetailLoad(session);
}

// Scope is changed only by the per-app switch. The vendor bulk-selection
// actions edit hidden checkboxes and would write target.txt for several apps at
// once, so they are removed from the app menu instead of pretending to be a
// temporary selection.
function ommegaHideBulkScopeActions() {
  for (const id of ["select-all", "deselect-all", "deselect-unnecessary"]) {
    const control = document.getElementById(id);
    if (!control) continue;
    const row = control.closest?.(".om-app-menu-item");
    (row || control).hidden = true;
  }
}

function ommegaInstallAppDetail() {
  const main = document.getElementById("om-main"), list = document.getElementById("apps-list");
  if (!main || !list || document.getElementById("om-app-detail")) return false;
  const detail = document.createElement("section"); detail.id = "om-app-detail"; detail.hidden = true; main.appendChild(detail);
  const updateCards = () => list.querySelectorAll(".card[data-package]").forEach(card => {
    if (!card.dataset.omDetailReady) {
      card.dataset.omDetailReady = "true"; card.setAttribute("role", "button"); card.tabIndex = 0;
    }
    ommegaUpdateAppCount(card);
  });
  updateCards(); new MutationObserver(updateCards).observe(list, {childList:true, subtree:true});
  document.addEventListener("change", event => {
    if (event.target?.id === "ommega-global-scope-enabled") setTimeout(updateCards, 50);
  }, true);
  setTimeout(updateCards, 900);
  list.addEventListener("pointerdown", event => { if (event.target.closest?.(".card")) event.stopPropagation(); }, true);
  list.addEventListener("click", event => {
    const card = event.target.closest?.(".card[data-package]");
    if (!card) return;
    event.preventDefault(); event.stopImmediatePropagation(); ommegaOpenAppDetail(card);
  }, true);
  list.addEventListener("keydown", event => {
    const card = event.target.closest?.(".card[data-package]");
    if (!card || !["Enter", " "].includes(event.key)) return;
    event.preventDefault(); event.stopImmediatePropagation(); ommegaOpenAppDetail(card);
  }, true);
  // The shared app reader owns startup/manual loads and their CAS snapshots;
  // no independent legacy bootstrap may later replace a fresh list or draft.
  const saveFab = document.getElementById("save");
  if (saveFab) { saveFab.hidden = true; saveFab.onclick = null; }
  ommegaHideBulkScopeActions();

  window.addEventListener("popstate", () => { if (ommegaDetail && history.state?.omAppDetail !== ommegaDetail.pkg) ommegaCloseAppDetail(); });
  // The page body also carries data-om-view; only the navigation buttons may
  // close the detail page when the user leaves the Apps view.
  document.querySelectorAll(".om-nav button[data-om-view]").forEach(button => button.addEventListener("click", () => {
    if (!ommegaDetail) return;
    const state = {...history.state}; delete state.omAppDetail; history.replaceState(state, ""); ommegaCloseAppDetail();
  }, true));
  window.addEventListener("back", event => {
    if (!ommegaDetail || document.querySelector("dialog[open],md-dialog[open]")) return;
    event.preventDefault(); event.stopImmediatePropagation(); history.back();
  }, true);
  document.addEventListener("keydown", event => {
    if (event.key !== "Escape" || !ommegaDetail || document.querySelector("dialog[open],md-dialog[open]")) return;
    event.preventDefault(); history.back();
  });
  document.body.classList.add("om-app-detail-ready");
  window.addEventListener("hashchange", ommegaRefreshCertificateCounts);
  document.addEventListener("visibilitychange", ommegaRefreshCertificateCounts);
  const countTimer = setInterval(ommegaRefreshCertificateCounts, 10000);
  window.addEventListener("pagehide", () => clearInterval(countTimer), {once:true});
  ommegaRefreshCertificateCounts();
  return true;
}

let ommegaAppLabelCache = null;
async function ommegaAppFallbackLabels() {
  if (ommegaAppLabelCache) return ommegaAppLabelCache;
  if (typeof fetch !== "function") return {};
  const controller = typeof AbortController === "function" ? new AbortController() : null;
  let timer;
  try {
    const result = await Promise.race([
      fetch("applist.json", controller ? {signal:controller.signal} : {}).then(response => response.ok ? response.json() : null),
      new Promise(resolve => { timer = setTimeout(() => { controller?.abort(); resolve(null); }, 12000); })
    ]);
    if (!Array.isArray(result)) return {};
    const labels = Object.create(null);
    for (const item of result) if (ommegaAuthPackage(item?.package_name) && typeof item.app_name === "string") labels[item.package_name] = item.app_name;
    return ommegaAppLabelCache = labels;
  } catch (_) { return {}; }
  finally { clearTimeout(timer); }
}

// The manager injects `ksu` as a Java object. Reading a method off that object
// and calling it later fails in Android WebView with "Java bridge method can't
// be invoked on a non-injected object", so every query keeps the live receiver.
// Labels are resolved in small batches and then package-by-package. A single
// oversized/failed batch must not turn an entire page of real app names into
// raw package ids (Android WebView can reject a large getPackagesInfo reply).
async function ommegaAppNames(pkgs, applist) {
  const names = new Map(), labeled = new Set();
  const take = info => {
    if (!info || typeof info !== "object") return;
    const pkg = info.packageName || info.package;
    const label = info.appLabel || info.appName || info.label;
    if (pkg && label && String(label).trim()) { names.set(pkg, String(label).trim()); labeled.add(pkg); }
  };
  for (const pkg of pkgs) {
    const cached = applist?.[pkg];
    if (cached && String(cached).trim()) { names.set(pkg, String(cached).trim()); labeled.add(pkg); }
    else names.set(pkg, pkg);
  }
  const bridge = globalThis.ksu;
  if (typeof bridge?.getPackagesInfo === "function" && pkgs.length) {
    for (let i = 0; i < pkgs.length; i += 24) {
      try {
        const infos = JSON.parse(bridge.getPackagesInfo(JSON.stringify(pkgs.slice(i, i + 24))));
        for (const info of Array.isArray(infos) ? infos : []) take(info);
      } catch (_) { /* retried one by one below */ }
    }
    for (const pkg of pkgs.filter(name => !labeled.has(name))) {
      try {
        const infos = JSON.parse(bridge.getPackagesInfo(JSON.stringify([pkg])));
        for (const info of Array.isArray(infos) ? infos : [infos]) take(info);
      } catch (_) { /* package stays on its package-id fallback */ }
    }
  } else if (typeof $packageManager !== "undefined") {
    for (const pkg of pkgs) {
      try {
        const label = $packageManager.getApplicationInfo(pkg, 0, 0).getLabel();
        if (label && String(label).trim()) names.set(pkg, String(label).trim());
      } catch (_) { /* keep the package id */ }
    }
  }
  return pkgs.map(pkg => ({appName: names.get(pkg) || pkg, packageName: pkg, labeled: labeled.has(pkg)}));
}



let ommegaAppRefreshRunning = null, ommegaAppRefreshQueued = null;
async function ommegaRefreshApps() {
  if (ommegaAppRefreshRunning) {
    if (!ommegaAppRefreshQueued) ommegaAppRefreshQueued = ommegaAppRefreshRunning.catch(() => {}).then(() => {
      ommegaAppRefreshQueued = null;
      return ommegaRefreshApps();
    });
    return ommegaAppRefreshQueued;
  }
  const button = document.getElementById("refresh");
  if (button) { button.disabled = true; button.setAttribute("aria-busy", "true"); }
  ommegaAppRefreshRunning = (async () => {
    if (ommegaAppScopeSaving || ommegaGlobalScopePending) throw new Error(ommegaDetailText("正在保存，请稍后刷新。", "Saving; refresh again shortly."));
    const generation = ++ommegaTargetSnapshotGeneration;
    const [target, security, system, injector, packages, fallbackLabels] = await Promise.all([
      ommegaReadAppFile(OMMEGA_APP_TARGET), ommegaReadAppFile(OMMEGA_TARGET_SECURITY), ommegaReadAppFile(OMMEGA_SYSTEM_APPS),
      ommegaReadOnly('base64 < "' + OMMEGA_SCOPE_CONFIG + '"'), ommegaReadOnly('pm list packages -3'), ommegaAppFallbackLabels()
    ]);
    if (Number(packages.errno) !== 0) throw new Error(packages.stderr || "Could not read apps");
    let scope = null, scopeError = "";
    try {
      if (Number(injector.errno) !== 0) throw new Error(injector.stderr || "Could not read global scope");
      scope = ommegaScopeSetting(new TextDecoder("utf-8", {fatal:true,ignoreBOM:true}).decode(Uint8Array.from(atob(injector.stdout.replace(/\s/g,"")), c => c.charCodeAt(0))));
    } catch (error) { scopeError = error.message; }
    const policy = ommegaEditSecurityPolicy(security, "com.ommega.validation", null);
    if (ommegaAppScopeSaving || ommegaGlobalScopePending) throw new Error(ommegaDetailText("正在保存，请稍后刷新。", "Saving; refresh again shortly."));
    const user = packages.stdout.split(/\r?\n/).map(row => row.replace(/^package:/, "").trim()).filter(ommegaAuthPackage);
    const extra = String(system || "").split(/\r?\n/).map(row => row.trim()).filter(ommegaAuthPackage);
    const installed = new Set([...user, ...extra]);
    const targetPackages = ommegaScopePackages(target || "");
    const labels = Object.assign(Object.create(null), fallbackLabels);
    for (const card of se.querySelectorAll(".card[data-package]")) {
      const pkg = card.getAttribute?.("data-package");
      const label = card.dataset?.omOriginalName || card.querySelector?.(".app-name")?.textContent;
      if (pkg && label) labels[pkg] = label;
    }
    // The list is the system's installed-app set, not a projection of
    // target.txt. System apps explicitly added to system_app remain visible so
    // they can be switched into scope later.
    const apps = await ommegaAppNames([...installed], labels);
    // No async policy write is allowed to race the final snapshot replacement.
    if (generation !== ommegaTargetSnapshotGeneration) throw new Error(ommegaDetailText("设置已变更，请再次刷新。", "Settings changed; refresh again."));
    if (ommegaAppScopeSaving || ommegaGlobalScopePending) throw new Error(ommegaDetailText("正在保存，请稍后刷新。", "Saving; refresh again shortly."));
    // Keep the scope file exactly as read. Uninstalled entries are retained so
    // a refresh never rewrites target.txt.
    Qe = targetPackages;
    ommegaTargetSnapshot = target;
    ommegaTargetModes = policy.modes;
    ommegaAppsBaseline = ommegaAppSettingsSnapshot(Qe);
    if (scope) ommegaGlobalScopeEnabled = scope.global;
    ommegaGlobalScopeKnown = Boolean(scope); ommegaGlobalScopeMessage = scopeError; ommegaScopeSync();
    const scrollY = ommegaPageScrollTop();
    $s(apps);
    await new Promise(resolve => requestAnimationFrame(() => requestAnimationFrame(resolve)));
    document.dispatchEvent(new Event("ommega-apps-rendered"));
    ommegaSetPageScrollTop(scrollY);
    await ommegaRefreshCertificateCounts();
    if (scopeError) throw new Error(scopeError);
    return "";
  })();
  try { return await ommegaAppRefreshRunning; }
  finally {
    ommegaAppRefreshRunning = null;
    if (button && !ommegaAppRefreshQueued) { button.disabled = false; button.setAttribute("aria-busy", "false"); }
  }
}

async function ommegaRefreshActiveView(view) {
  if (view === "apps") {
    if (ommegaDetail) return ommegaDetailLoad(ommegaDetail.session, true);
    return ommegaRefreshApps();
  }
  if (view === "settings") {
    if (typeof ommegaRefreshPropertySummary === "function") void ommegaRefreshPropertySummary();
    const box = document.getElementById("ommega-global-compat");
    if (ommegaCompatSaving) throw new Error(ommegaDetailText("正在保存，请稍后刷新。", "Saving; refresh again shortly."));
    if (box) {
      const revision = ommegaCompatRevision;
      box.disabled = true;
      try {
        const {enabled} = await ommegaReadTargetCompat();
        if (revision !== ommegaCompatRevision) throw new Error(ommegaDetailText("设置已变更，请再次刷新。", "Settings changed; refresh again."));
        if (ommegaCompatSaving) throw new Error(ommegaDetailText("正在保存，请稍后刷新。", "Saving; refresh again shortly."));
        ommegaCompatEnabled = enabled; box.checked = enabled;
        const status = document.getElementById("ommega-global-compat-status");
        if (status) status.textContent = "";
      } finally { if (!ommegaCompatSaving) box.disabled = false; }
    }
    if (ommegaCapabilityBusy) throw new Error(ommegaDetailText("系统能力正在读取或保存，请稍后刷新。", "System capability settings are busy; refresh again shortly."));
    if (!document.getElementById("ommega-capability-dialog")?.open) await ommegaCapabilityRefresh();
    if (!ommegaCapabilityState) throw new Error(ommegaDetailText("系统能力状态无法读取。", "Could not read system capability status."));
  }
}
document.addEventListener("ommega-refresh", event => { event.detail.promise = ommegaRefreshActiveView(event.detail.view); });
function ommegaBindAppRefresh() {
  const button = document.getElementById("refresh");
  if (!button || button.dataset.omRefreshReady) return;
  button.dataset.omRefreshReady = "true";
  // The vendor button also has a legacy/delegated click listener. Capture the
  // action first so qt() cannot clear drafts or launch a second unawaited load.
  button.addEventListener("click", async event => {
    event.preventDefault(); event.stopImmediatePropagation();
    const output = document.getElementById("om-updated");
    if (output) output.textContent = ommegaDetailText("正在刷新应用…", "Refreshing apps…");
    try {
      const note = await ommegaRefreshApps();
      if (output) output.textContent = note || ommegaDetailText("应用列表已刷新。", "App list refreshed.");
    } catch (error) { if (output) output.textContent = ommegaDetailText("刷新失败", "Refresh failed") + ": " + error.message; }
  }, true);
}
async function ommegaLoadApps() {
  try { await ommegaRefreshApps(); return true; }
  catch (error) {
    ommegaGlobalScopeKnown = false;
    ommegaGlobalScopeMessage = ommegaDetailText("应用读取失败，请刷新重试。", "Could not read apps. Refresh to retry.") + " " + error.message;
    ommegaScopeSync();
    const output = document.getElementById("om-updated");
    if (output) output.textContent = ommegaGlobalScopeMessage;
    const loader = document.querySelector(".loading");
    if (loader) loader.style.display = "none";
    return false;
  }
}
function ommegaUseAppReader() {
  // Both startup and later legacy callers must use the same queued, read-only
  // reader. Calling the old qt() would clear the draft before Mi() even runs.
  Mi = ommegaLoadApps;
  if (typeof qt === "function") qt = ommegaLoadApps;
}
ommegaInstallAppDetail();
void ommegaRefreshPropertySummary();
if (typeof window !== "undefined") {
  ommegaUseAppReader();
  window.addEventListener("ommega-settings-ready", () => { ommegaInstallAppDetail(); ommegaHideBulkScopeActions(); void ommegaRefreshPropertySummary(); ommegaBindAppRefresh(); ommegaUseAppReader(); });
  ommegaBindAppRefresh();
}

// ── Ommega diagnostics: level-2 overview and level-3 feature pages ──────────
// Applied by scripts/webui-patch.py. All probes are read-only; the only write
// is the debug-logging master switch, which rewrites the A-side config. KeyMint
// applies the level through its config watcher and nothing is restarted.
const OMMEGA_DIAG_FLAT = "/data/adb/ommega/ommegadata/config";
const OMMEGA_DIAG_TOML = "/data/adb/ommega/ommegadata/config.toml";
const OMMEGA_DIAG_SPL_FILE = "/data/misc/keystore/ommega/data/spl-status.json";
const OMMEGA_DIAG_PROBE_PKG = "aprobes.agap";
const OMMEGA_DIAG_PROBE_FILE = "/storage/emulated/0/Android/data/aprobes.agap/files/a-gap-probe.txt";
let ommegaDiagUnlocked = false, ommegaDiagBusy = false, ommegaDiagMaster = false;
const OMMEGA_DIAG_UNLOCK_KEY = "ommega.diag.unlocked";

function ommegaDiagStoredUnlock() {
  try { return localStorage.getItem(OMMEGA_DIAG_UNLOCK_KEY) === "1"; } catch { return false; }
}
function ommegaDiagStoreUnlock(value) {
  try { value ? localStorage.setItem(OMMEGA_DIAG_UNLOCK_KEY, "1") : localStorage.removeItem(OMMEGA_DIAG_UNLOCK_KEY); } catch {}
}

function ommegaDiagEsc(value) {
  return String(value == null ? "" : value).replace(/[&<>]/g, c => ({"&":"&amp;","<":"&lt;",">":"&gt;"}[c]));
}
function ommegaDiagT(zh, en) { return ommegaUiLocalize(zh + " / " + en); }

// One read-only command per page; the shell keeps every probe bounded.
const OMMEGA_DIAG_PAGES = [
  { id: "diag-spl", zh: "SPL 来源与差异（只读）", en: "SPL sources and differences (read-only)",
    zhNote: "仅显示已发布的本机来源与 B 端缓存；属性、HAL 配置和缓存都不等于 TA 或固件证明。缺失即未知，不拉取 profile、不调用 HAL、不修改 A 端日期。",
    enNote: "Published local sources and cached B snapshots only. Properties, HAL configuration and caches are not TA or firmware proof. Missing means unknown: no profile fetch, HAL call or A-side date change.",
    command: "cat '" + OMMEGA_DIAG_SPL_FILE + "' 2>/dev/null" },
  { id: "diag-keymint", zh: "KeyMint 密钥服务", en: "KeyMint keystore",
    zhNote: "本地 / 中继两种模式下的签名、证明与认证", enNote: "Signing, attestation and authentication in both modes",
    command: ["set +e",
      'C=/data/adb/ommega/ommegadata/config.toml',
      'L=/data/adb/ommega/ommegadata/logs/keymint.log',
      'echo "==mode"', 'grep -E "^(enabled|url|device_id) " "$C" 2>/dev/null',
      'echo "==relaymode"', 'cat /data/misc/keystore/ommega/data/relay-mode 2>/dev/null',
      'T=/data/local/tmp/om-diag-tail',
      'tail -c 262144 "$L" > "$T" 2>/dev/null',
      'echo "==signals"',
      'grep -a -c "certificate_policy=local" "$T" 2>/dev/null',
      'grep -a -c "failing Device" "$T" 2>/dev/null',
      'echo "==recent"',
      'grep -a -E "certificate_policy|failing Device|ErrorCode|remote_attest_identity" "$T" 2>/dev/null | tail -n 30',
      'echo "==tail"', 'tail -n 40 "$L" 2>/dev/null'].join("\n") },
  { id: "diag-injector", zh: "注入器 Injector", en: "Injector",
    zhNote: "按应用的路由决策与改写失败", enNote: "Per-app routing decisions and rewrite failures",
    command: ["set +e",
      'L=/data/local/tmp/om-diag-tail-i',
      'tail -c 262144 /data/adb/ommega/ommegadata/logs/injector.log > "$L" 2>/dev/null',
      'echo "==counts"',
      'grep -a -c "event=route" "$L" 2>/dev/null',
      'grep -a -c "allowed=false" "$L" 2>/dev/null',
      'echo "==packages"',
      'grep -a -o "packages=\[[^]]*\]" "$L" 2>/dev/null | sort | uniq -c | sort -rn | head -n 8',
      'echo "==failures"',
      'grep -a "failed for uid=" "$L" 2>/dev/null | tail -n 20'].join("\n") },
  { id: "diag-relay", zh: "中继连接 Relay", en: "Relay connection",
    zhNote: "服务器、设备标识与最近一次往返结果", enNote: "Server, device id and the latest round trip",
    command: ["set +e",
      'D=/data/adb/ommega/ommegadata',
      'echo "==config"', 'grep -E "^(url|device_id|remote|tls_insecure):" "$D/config" 2>/dev/null',
      'echo "==health"', 'cat "$D/remote-health.json" 2>/dev/null; echo',
      'echo "==last"',
      'grep -a "relay_roundtrip" "$D/logs/keymint.log" 2>/dev/null | tail -n 6'].join("\n") },
  { id: "diag-cpu", zh: "设备属性视图", en: "Device property view",
    zhNote: "中继的 CPU 与设备属性或本机的设备属性是否真正注入；应用侧详情需在诊断中启用「启用调试日志」并重启目标应用",
    enNote: "Whether the relay CPU/device properties or local device properties reached the app; enable Debug logging in Diagnostics and restart the target app for app-side details",
    command: ["set +e",
      'D=/data/misc/keystore/ommega/data',
      'mode=$(cat "$D/relay-mode" 2>/dev/null) || mode=',
      'echo "==mode"', 'printf "%s\\n" "$mode"',
      'case "$mode" in',
      'local)',
      'echo "==config"', 'cat "$D/local-device-props.conf" 2>/dev/null; echo',
      'echo "==profile"', 'cat "$D/local-device-profile.conf" 2>/dev/null; echo ;;',
      'remote)',
      'echo "==config"', 'cat "$D/cpu-mask.conf" 2>/dev/null; echo',
      'echo "==profile"', 'test -f "$D/cpu-mask-profile.conf" && echo present || echo missing ;;',
      'esac',
      'echo "==log"', 'logcat -d -v raw -s MaskCPU 2>/dev/null | tail -n 30'].join("\n") },
  { id: "diag-soter", zh: "SOTER 软件 TA", en: "SOTER software TA",
    zhNote: "接管状态、设备标识与最近错误；详细叙述由调试总阀控制并写入 soterta.debug",
    enNote: "Takeover state, device id and recent errors; narration follows the master switch and lands in soterta.debug",
    command: ["set +e",
      'S=/data/adb/ommega/soterta',
      'echo "==enabled"', '[ -f "$S/enabled" ] && echo on || echo off',
      'echo "==status"', 'cat "$S/status.json" 2>/dev/null; echo',
      'echo "==errors"', 'tail -n 20 "$S/soterta.err" 2>/dev/null',
      'echo "==narration"', 'tail -n 20 "$S/soterta.debug" 2>/dev/null',
      'echo "==logs"',
      'grep -a -i "soter" /data/adb/ommega/ommegadata/logs/keymint.log 2>/dev/null | tail -n 10'].join("\n") }
];

// ---------------------------------------------------------------- helpers
function ommegaDiagB64(text) { return btoa(unescape(encodeURIComponent(text))); }
async function ommegaDiagRead(path) {
  const response = await ommegaReadOnly("cat '" + path + "' 2>/dev/null");
  return response && Number(response.errno) === 0 ? String(response.stdout || "") : "";
}
async function ommegaDiagWrite(path, text) {
  return _("printf '%s' '" + ommegaDiagB64(text) + "' | base64 -d > '" + path + "'");
}
function ommegaDiagSetFlat(text, on) {
  return String(text).replace(/^(\s*debug_logging:\s*)(true|false)/m, "$1" + (on ? "true" : "false"));
}
function ommegaDiagSetToml(text, on, currentLevel) {
  // Turning logging on must never weaken an existing trace configuration.
  const level = on ? (currentLevel === "trace" ? "trace" : "debug") : "info";
  return String(text)
    .replace(/^(\s*log_level\s*=\s*)"[^"]*"/m, "$1\"" + level + "\"")
    .replace(/^(\s*debug_logging\s*=\s*)(true|false)/m, "$1" + (on ? "true" : "false"));
}

function ommegaDiagItem(ok, zh, en, adviceZh, adviceEn) {
  return { ok, zh, en, adviceZh, adviceEn };
}

function ommegaDiagItemMark(item) {
  return item.informational ? "· " : item.ok === true ? "\u2713 " : item.ok === false ? "\u26a0 " : "? ";
}
function ommegaDiagRenderItems(target, items) {
  target.innerHTML = "<ul class=\"om-diag-list\">" + items.map(item => {
    const hint = item.ok === true || item.informational || (!item.adviceZh && !item.adviceEn) ? "" : "<span>" + ommegaDiagEsc(ommegaDiagT("建议：", "Advice: ") +
      ommegaDiagT(item.adviceZh, item.adviceEn)) + "</span>";
    return "<li class=\"om-diag-row\"><div class=\"om-diag-row-body\"><strong>" +
      ommegaDiagItemMark(item) + ommegaDiagEsc(ommegaDiagT(item.zh, item.en)) +
      "</strong>" + hint + "</div></li>";
  }).join("") + "</ul>";
}

// Status schema v1 is published by the daemon; never infer one source from another.
// B/profile and certificate records are snapshots, not fresh HAL observations.
function ommegaDiagParseSpl(raw) {
  let status;
  try { status = JSON.parse(String(raw || "")); } catch { return null; }
  if (!status || status.version !== 1 || status.policy !== "a-native-read-only" ||
      !status.sources || typeof status.sources !== "object" || Array.isArray(status.sources)) return null;
  return status;
}
function ommegaDiagSplValue(source, field) {
  const item = source && typeof source === "object" ? source[field] : null;
  const value = item && typeof item === "object" ? item.value : null;
  if ((typeof value === "number" && Number.isSafeInteger(value) && value >= 0) ||
      (typeof value === "string" && value.trim() && value.length <= 120)) return String(value);
  return null;
}
function ommegaDiagSplItems(raw) {
  const status = ommegaDiagParseSpl(raw);
  const match = status && status.match;
  const verdict = match && ["unknown", "matched", "mismatch"].includes(match.status) ? match.status : "unknown";
  const reason = match && typeof match.reason === "string" ? match.reason.slice(0, 300) : "";
  const summary = {...ommegaDiagItem(verdict === "mismatch" ? false : null,
    "SPL 发布快照对比：" + ({unknown:"未知", matched:"快照相符（非证书验收）", mismatch:"有差异"})[verdict] + (reason ? " · " + reason : ""),
    "Published SPL snapshot comparison: " + verdict + " (not certificate validation)" + (reason ? " · " + reason : ""),
    "仅核对已发布来源；不要在 A 端设置补丁日期。", "Review the published sources only; do not set A-side patch dates."), informational:verdict === "matched"};
  const rows = [summary];
  for (const [key, zh, en] of [
    ["firmware", "固件来源（仅原始值）", "Firmware source (original values only)"],
    ["android_properties", "Android 属性（仅观察）", "Android properties (observations only)"],
    ["hal_configured", "HAL 配置（非 TA 证明）", "HAL configuration (not TA proof)"],
    ["ta_observed", "TA 已观测值", "Observed TA values"],
    ["remote_profile", "B/profile 缓存（快照，非实时 HAL）", "B/profile cache (snapshot, not live HAL)"],
    ["certificate", "证书记录（快照，非实时 HAL）", "Certificate record (snapshot, not live HAL)"]
  ]) {
    const source = status && status.sources[key];
    const values = [];
    for (const field of ["system", "boot", "vendor", "os_version"]) {
      const value = ommegaDiagSplValue(source, field);
      const entry = source && source[field];
      const origin = entry && typeof entry.source === "string" ? entry.source.slice(0, 160) : "";
      const rawValue = entry && (typeof entry.raw === "string" || typeof entry.raw === "number") ? String(entry.raw).slice(0, 120) : "";
      const reason = entry && typeof entry.reason === "string" ? entry.reason.slice(0, 160) : "";
      const state = entry && typeof entry.state === "string" ? entry.state.slice(0, 60) : "";
      values.push(field + "=" + (value === null ? "unknown" : value) + (origin ? " [" + origin + "]" : "") +
        (rawValue && rawValue !== value ? " (raw=" + rawValue + ")" : "") +
        (state || reason ? " (" + [state, reason].filter(Boolean).join(": ") + ")" : ""));
    }
    rows.push({...ommegaDiagItem(null, zh + "：" + values.join(" · "), en + ": " + values.join(" · "), "", ""), informational:true});
  }
  return rows;
}

// Each feature page answers the same three questions: what is wrong, what the
// device actually shows, and what to do next.
function ommegaDiagPageItems(page, output) {
  if (page.id === "diag-spl") return ommegaDiagSplItems(output);
  const lines = String(output || "").split("\n");
  const pick = prefix => {
    const index = lines.indexOf("==" + prefix);
    if (index < 0) return [];
    const out = [];
    for (let i = index + 1; i < lines.length && !lines[i].startsWith("=="); i++) if (lines[i].trim()) out.push(lines[i].trim());
    return out;
  };
  const items = [];
  if (page.id === "diag-keymint") {
    const mode = pick("mode");
    const relayMode = (pick("relaymode")[0] || "").trim().toLowerCase();
    const relay = relayMode ? relayMode !== "local" : mode.some(line => /^enabled\s*=\s*true/.test(line));
    const signals = pick("signals").map(Number);
    const recent = pick("recent");
    const failure = signals[1] || 0;
    const cutoff = Date.now() - 15 * 60 * 1000;
    const inWindow = line => {
      const match = /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})/.exec(line);
      if (!match) return false;
      const stamp = Date.parse(match[1].replace(" ", "T") + "Z");
      return Number.isFinite(stamp) && stamp >= cutoff;
    };
    const recentLocal = recent.filter(line => line.indexOf("certificate_policy=local") >= 0 && inWindow(line)).length;
    const recentFailure = recent.filter(line => /failing Device|ErrorCode\(-/.test(line) && inWindow(line)).length;
    items.push(ommegaDiagItem(true, "当前模式：" + (relay ? "中继" : "本地"), "Mode: " + (relay ? "relay" : "local"), "", ""));
    items.push(ommegaDiagItem(true, "本地出证次数：" + (signals[0] || 0), "Local certificates: " + (signals[0] || 0), "", ""));
    items.push(ommegaDiagItem(failure === 0, "失败生成次数：" + failure, "Failed generations: " + failure,
      "打开「请求异常」查看具体应用与错误码", "Open Request failures for the app and error code"));
    items.push(ommegaDiagItem(recentFailure === 0,
      "最近 15 分钟：本地出证 " + recentLocal + " 次 · 失败 " + recentFailure + " 次",
      "Last 15 minutes: " + recentLocal + " local certificates, " + recentFailure + " failures",
      "最近有失败：打开「请求异常」查看具体应用", "Recent failures; open Request failures for the app"));
    items.push(ommegaDiagItem(true, "近期关键记录：" + recent.length + " 条",
      "Recent key events: " + recent.length, "", ""));
  } else if (page.id === "diag-injector") {
    const counts = pick("counts").map(Number);
    const failures = pick("failures");
    items.push(ommegaDiagItem((counts[0] || 0) > 0, "路由调用：" + (counts[0] || 0), "Routed calls: " + (counts[0] || 0),
      "注入器尚未记录路由，确认受管应用已启动且模块已生效", "No routed calls yet; confirm a managed app started with the module active"));
    items.push(ommegaDiagItem((counts[1] || 0) === 0, "被拒绝：" + (counts[1] || 0), "Denied: " + (counts[1] || 0),
      "有调用被拒绝：检查应用是否在「应用作用域」内以及策略模式", "Some calls were denied; check the app scope and policy mode"));
    items.push(ommegaDiagItem(failures.length === 0, "失败记录：" + failures.length + " 条", "Failures: " + failures.length,
      "查看下方原始日志，确认失败的具体方法与错误", "Read the raw log below for the failing method and error"));
  } else if (page.id === "diag-relay") {
    const config = pick("config").join(" ");
    const health = pick("health").join(" ");
    const hasUrl = /url:/.test(config);
    let verdict = "unknown";
    try {
      const parsed = JSON.parse(health.slice(health.indexOf("{"), health.lastIndexOf("}") + 1));
      const failed = Number(parsed.last_error_unix || 0), okAt = Number(parsed.last_ok_unix || 0);
      verdict = parsed.last_kind === "error" || failed > okAt ? "error" : okAt > 0 ? "ok" : "unknown";
    } catch {}
    items.push(ommegaDiagItem(hasUrl, "服务器与设备 ID：" + (hasUrl ? "已配置" : "缺失"),
      "Server and device id: " + (hasUrl ? "configured" : "missing"),
      "在「远程连接」中填写服务器地址、设备 ID 与 token", "Fill the server URL, device id and token under Remote connection"));
    items.push(ommegaDiagItem(verdict === "ok", "最近往返：" + verdict, "Last round trip: " + verdict,
      "检查 token 是否与 B 端一致、B 端是否在线，以及服务器端口是否可达",
      "Check that the token matches B, that B is online and the server port is reachable"));
  } else if (page.id === "diag-cpu") {
    // Exact marker, never lowercased: an unknown or concatenated value is not a
    // mode, and neither config family is trusted.
    const mode = pick("mode").join("\n").trim();
    if (mode !== "local" && mode !== "remote") {
      items.push(ommegaDiagItem(null, "设备属性模式：未发布或无法识别",
        "Device property mode: unpublished or unrecognized",
        "在设置中重新确认一次中继/本机模式，让守护进程发布 relay-mode；模式未知时不会读取任何配置",
        "Confirm the relay/local mode in settings so the daemon publishes relay-mode; no config is read while the mode is unknown"));
      return items;
    }
    const local = mode === "local";
    const configLines = pick("config");
    const enabled = configLines.includes("enabled=true");
    const scopePackages = configLines.filter(line => line.startsWith("package=")).map(line => line.slice(8));
    const profileLines = pick("profile");
    let profileReady, profileItem;
    if (local) {
      const manufacturer = (profileLines.find(line => line.startsWith("manufacturer=")) || "").slice(13);
      const source = (profileLines.find(line => line.startsWith("source=")) || "").slice(7);
      profileReady = !!manufacturer;
      items.push(ommegaDiagItem(enabled, "本机设备属性：" + (enabled ? "已启用" : "未启用"),
        "Local device properties: " + (enabled ? "enabled" : "disabled"),
        "在「设备属性」中启用并选择目标应用", "Enable them under Device properties and pick the target apps"));
      profileItem = ommegaDiagItem(profileReady, manufacturer ? "Keybox 制造商：" + manufacturer + "（" + source + "）" : "Keybox 制造商：缺失",
        manufacturer ? "Keybox manufacturer: " + manufacturer + " (" + source + ")" : "Keybox manufacturer: missing",
        "导入包含 RKP 制造商信息的 keybox 后重试", "Import a keybox whose RKP certificate carries manufacturer information");
    } else {
      const profilePresent = (profileLines[0] || "") === "present";
      profileReady = profilePresent;
      items.push(ommegaDiagItem(enabled, "属性视图：" + (enabled ? "已启用" : "未启用"),
        "Property view: " + (enabled ? "enabled" : "disabled"),
        "在「CPU 与设备属性」中启用并选择目标应用", "Enable it under CPU and device properties and pick the target apps"));
      profileItem = ommegaDiagItem(profilePresent, "设备快照：" + (profilePresent ? "已存在" : "缺失"),
        "Device snapshot: " + (profilePresent ? "present" : "missing"),
        "先在中继端拉取一次设备快照，再启用属性视图", "Pull a device snapshot from the relay before enabling the view");
    }
    items.push(profileItem);
    // Final app self-check lines only. A companion status line is never a
    // success: a newer same-mode companion without a final yes/no verdict means
    // unverified, and other-mode records cannot affect this mode's result.
    const finalPattern = local
      ? /^package=([a-zA-Z0-9_.]+) local device-property view complete=(yes|no)(?: |$)/
      : /^package=([a-zA-Z0-9_.]+) B identity view complete=(yes|no)(?: |$)/;
    const modeTag = local ? "mode=local" : "mode=relay";
    let verdict = null;
    for (const line of pick("log")) {
      const match = finalPattern.exec(line);
      if (match) { verdict = { pkg: match[1], yes: match[2] === "yes" }; continue; }
      if (line.indexOf("companion post-specialize shared status:") === 0 && line.endsWith(" " + modeTag)) verdict = null;
    }
    // A stale success for an app that left the active scope, or recorded while
    // the view was disabled or the profile missing, must not be shown.
    if (verdict && (!enabled || !profileReady || !scopePackages.includes(verdict.pkg))) verdict = null;
    const verdictOk = verdict ? verdict.yes : null;
    const verdictText = verdict
      ? (verdict.yes ? "完成" : "未完成") + "（" + verdict.pkg + "）"
      : "无最终记录";
    items.push(ommegaDiagItem(verdictOk,
      "应用自检：" + verdictText + "（应用内视图自检，非硬件证明）",
      "App self-check: " + (verdict ? (verdict.yes ? "complete" : "incomplete") + " (" + verdict.pkg + ")" : "no final record") + " (in-app view self-check, not hardware attestation)",
      "启用诊断中的调试日志并重新打开目标应用；companion 状态不是最终结果，请以 complete=yes/no 行为准",
      "Enable debug logging in Diagnostics and reopen the target app; the companion status is not final - only complete=yes/no lines count"));
  } else if (page.id === "diag-soter") {
    const enabled = (pick("enabled")[0] || "off") === "on";
    const status = pick("status").join(" ");
    const errors = pick("errors");
    const narration = pick("narration");
    const running = /"running"\s*:\s*(true|1)/.test(status);
    items.push(ommegaDiagItem(true, "软件 TA：" + (enabled ? "已请求接管" : "未启用"),
      "Software TA: " + (enabled ? "takeover requested" : "disabled"), "", ""));
    items.push(ommegaDiagItem(!enabled || running, "运行状态：" + (running ? "运行中" : enabled ? "未运行" : "原厂 HAL"),
      "Runtime: " + (running ? "running" : enabled ? "not running" : "stock HAL"),
      "接管未完成：查看状态文件与错误日志，或先关闭接管恢复原厂 HAL",
      "Takeover is incomplete; check the status file and error log, or disable takeover"));
    items.push(ommegaDiagItem(errors.length === 0, "错误记录：" + errors.length + " 条", "Error lines: " + errors.length,
      "查看下方原始日志中的 soterta.err", "Read soterta.err in the raw log below"));
    items.push(ommegaDiagItem(true, "详细叙述：" + narration.length + " 条（由调试总阀控制）",
      "Narration lines: " + narration.length + " (driven by the master switch)", "", ""));
  }
  return items;
}

async function ommegaDiagLoad(page) {
  const summary = document.getElementById("om-" + page.id + "-summary");
  const output = document.getElementById("om-" + page.id + "-out");
  if (!output) return;
  output.textContent = ommegaDiagT("读取中…", "Reading…");
  // Let the route change paint before the shell work starts.
  await new Promise(resolve => setTimeout(resolve, 0));
  const response = page.id === "diag-cpu" ? await ommegaReadOnly(page.command) : await ommegaDiagCached(page.id, page.command);
  const text = String((response && response.stdout) || "");
  output.textContent = text.trim() || ommegaDiagT("(无输出)", "(no output)");
  if (summary) ommegaDiagRenderItems(summary, ommegaDiagPageItems(page, text));
}

function ommegaDiagEnsurePages() {
  const anchor = document.getElementById("om-settings");
  for (const page of OMMEGA_DIAG_PAGES) {
    const id = "om-" + page.id;
    if (document.getElementById(id) || !anchor) continue;
    const section = document.createElement("section");
    section.id = id;
    section.className = "om-view";
    section.hidden = true;
    section.setAttribute("aria-label", ommegaDiagT(page.zh, page.en));
    section.innerHTML = "<div class=\"om-page-heading\"><h1>" + ommegaDiagEsc(ommegaDiagT(page.zh, page.en)) + "</h1><p>" +
      ommegaDiagEsc(ommegaDiagT(page.zhNote, page.enNote)) + "</p></div>" +
      "<section class=\"panel settings-group\"><ul class=\"om-diag-summary\" id=\"om-" + page.id + "-summary\"></ul>" +
      "<button type=\"button\" class=\"om-button secondary\" id=\"om-" + page.id + "-run\">" +
      ommegaDiagEsc(ommegaDiagT("重新抓取", "Collect again")) + "</button>" +
      "<pre class=\"om-diag-log\" id=\"om-" + page.id + "-out\"></pre></section>";
    anchor.after(section);
    document.getElementById("om-" + page.id + "-run").onclick = () => { void ommegaDiagLoad(page); };
  }
}

let ommegaDiagMasterRefreshAt = 0;

async function ommegaDiagRefreshMaster(force = false) {
  // Re-entering the page re-reads two small files; throttle it so navigation
  // stays snappy while the state still settles within a couple of seconds.
  if (!force && Date.now() - ommegaDiagMasterRefreshAt < 2000) return;
  ommegaDiagMasterRefreshAt = Date.now();
  const toml = await ommegaDiagRead(OMMEGA_DIAG_TOML);
  const level = (toml.match(/^\s*log_level\s*=\s*"([^"]+)"/m) || [])[1] || "info";
  ommegaDiagMaster = level === "debug" || level === "trace";
  ommegaDiagUnlocked = ommegaDiagMaster && ommegaDiagStoredUnlock();
  const toggle = document.getElementById("om-diag-master");
  if (toggle) toggle.checked = ommegaDiagMaster;
  const note = document.getElementById("om-diag-master-note");
  if (note) note.textContent = ommegaDiagMaster
    ? ommegaDiagT("调试日志已开启。请复现问题，然后解锁功能诊断。", "Debug logging is on. Reproduce the issue, then unlock feature diagnostics.")
    : ommegaDiagT("调试日志已关闭。开启后可抓取详细记录。", "Debug logging is off. Enable it to capture detailed records.");
  const unlock = document.getElementById("om-diag-unlock");
  if (unlock) unlock.hidden = !ommegaDiagMaster;
  let version = document.getElementById("om-diag-version");
  if (!version) {
    const anchor = document.getElementById("om-diag-unlock-note");
    if (anchor) {
      version = document.createElement("p");
      version.id = "om-diag-version";
      version.className = "note";
      anchor.after(version);
    }
  }
  const rotationSelect = document.getElementById("om-diag-rotation");
  if (rotationSelect) {
    const rotationFile = await ommegaDiagRead(OMMEGA_DIAG_ROTATION);
    const match = /max_size_mb\s*=\s*(\d+)/.exec(rotationFile);
    rotationSelect.value = match ? String(Number(match[1]) || 4) : "4";
    const note = document.getElementById("om-diag-rotation-note");
    if (note && !match) note.textContent = ommegaDiagT("当前使用默认 4 MB。", "Default 4 MB is in use.");
    else if (note) note.textContent = ommegaDiagT("当前：" + rotationSelect.value + " MB。",
      "Current: " + rotationSelect.value + " MB.");
  }
  if (version) {
    const prop = version.dataset.version
      ? {stdout: version.dataset.version}
      : await ommegaReadOnly("grep -E '^version=' /data/adb/modules/ommega/module.prop 2>/dev/null");
    const value = String((prop && prop.stdout) || "").replace("version=", "").trim();
    if (value) version.dataset.version = value;
    version.textContent = ommegaDiagT("模块版本：", "Module: ") + (value || "unknown");
  }
  ommegaDiagApplyUnlock();
}

function ommegaDiagApplyUnlock() {
  const host = document.getElementById("om-diag-features");
  if (host) host.hidden = !(ommegaDiagMaster && ommegaDiagUnlocked);
  const note = document.getElementById("om-diag-unlock-note");
  if (note) note.textContent = ommegaDiagUnlocked
    ? ommegaDiagT("诊断已解锁。", "Diagnostics unlocked.")
    : ommegaDiagT("完成复现后点击上面的按钮解锁。", "After reproducing, tap the button above to unlock.");
}

async function ommegaDiagSetMaster(on) {
  if (ommegaDiagBusy) return;
  ommegaDiagBusy = true;
  try {
    const [toml, flat] = await Promise.all([ommegaDiagRead(OMMEGA_DIAG_TOML), ommegaDiagRead(OMMEGA_DIAG_FLAT)]);
    await ommegaDiagWrite(OMMEGA_DIAG_TOML, ommegaDiagSetToml(toml, on, (toml.match(/^\s*log_level\s*=\s*"([^"]+)"/m) || [])[1] || "info"));
    await ommegaDiagWrite(OMMEGA_DIAG_FLAT, ommegaDiagSetFlat(flat, on));
    await _("mkdir -p /data/adb/ommega/soterta; " +
      (on ? "touch " + OMMEGA_DIAG_SOTER_DEBUG : "rm -f " + OMMEGA_DIAG_SOTER_DEBUG + " /data/adb/ommega/soterta/soterta.debug"));
    ommegaDiagUnlocked = false;
    ommegaDiagStoreUnlock(false);
  } finally {
    ommegaDiagBusy = false;
    await ommegaDiagRefreshMaster(true);
  }
}


// Clear every module log. The services recreate their log files on the next
// write, so nothing is restarted.
async function ommegaDiagClearLogs() {
  const note = document.getElementById("om-diag-clear-note");
  const show = text => { if (note) note.textContent = text; };
  show(ommegaDiagT("正在清除…", "Clearing…"));
  const command = ["set +e",
    'D=/data/adb/ommega/ommegadata/logs',
    'count=0; bytes=0',
    'for f in "$D"/*.log "$D"/*.log.1 "$D"/*.log.2 "$D"/*.log.3; do',
    '  [ -f "$f" ] || continue',
    '  s=$(stat -c %s "$f" 2>/dev/null || echo 0)',
    '  bytes=$((bytes+s)); count=$((count+1)); rm -f "$f"',
    'done',
    'if [ -f /data/adb/ommega/soterta/soterta.err ]; then',
    '  s=$(stat -c %s /data/adb/ommega/soterta/soterta.err 2>/dev/null || echo 0)',
    '  bytes=$((bytes+s)); count=$((count+1)); rm -f /data/adb/ommega/soterta/soterta.err',
    'fi',
    'echo "count=$count bytes=$bytes"'].join("\n");
  try {
    const response = await _ (command);
    const output = String((response && (response.stdout || response.stderr)) || "");
    const match = /count=(\d+) bytes=(\d+)/.exec(output);
    if (!match) { show(ommegaDiagT("清除失败：", "Clear failed: ") + output.slice(0, 120)); return; }
    const size = Number(match[2]) >= 1048576
      ? (Number(match[2]) / 1048576).toFixed(1) + " MB"
      : Math.round(Number(match[2]) / 1024) + " KB";
    show(ommegaDiagT("已清除 " + match[1] + " 个日志文件（" + size + "），服务会在下一条日志时自动新建文件。",
      "Cleared " + match[1] + " log files (" + size + "); the services recreate them on their next log line."));
  } catch (error) {
    show(ommegaDiagT("清除失败：", "Clear failed: ") + String(error).slice(0, 120));
  }
}

function ommegaDiagInit() {
  const master = document.getElementById("om-diag-master");
  if (master && !master.dataset.bound) {
    master.dataset.bound = "1";
    master.addEventListener("change", () => { void ommegaDiagSetMaster(master.checked); });
  }
  const clear = document.getElementById("om-diag-clear");
  if (clear && !clear.dataset.bound) {
    clear.dataset.bound = "1";
    let armed = false;
    clear.onclick = () => {
      if (!armed) {
        armed = true;
        clear.textContent = ommegaDiagT("确认清除？", "Confirm clear?");
        setTimeout(() => { if (armed) { armed = false; clear.textContent = ommegaDiagT("清除", "Clear"); } }, 5000);
        return;
      }
      armed = false;
      clear.textContent = ommegaDiagT("清除", "Clear");
      void ommegaDiagClearLogs();
    };
  }
  const rotation = document.getElementById("om-diag-rotation");
  if (rotation && !rotation.dataset.bound) {
    rotation.dataset.bound = "1";
    rotation.onchange = async () => {
      const note = document.getElementById("om-diag-rotation-note");
      const megabytes = Number(rotation.value) || 4;
      await ommegaDiagWrite(OMMEGA_DIAG_ROTATION, "max_size_mb=" + megabytes + "\n");
      if (note) note.textContent = ommegaDiagT(
        "已设为 " + megabytes + " MB，下次模块服务启动（例如重启设备）后生效。",
        "Set to " + megabytes + " MB; it applies the next time the module services start (for example after a reboot).");
    };
  }
  const unlock = document.getElementById("om-diag-unlock");
  if (unlock && !unlock.dataset.bound) {
    unlock.dataset.bound = "1";
    unlock.onclick = () => { ommegaDiagUnlocked = true; ommegaDiagStoreUnlock(true); ommegaDiagApplyUnlock(); };
  }
  const host = document.getElementById("om-diag-features");
  if (host) {
    // Bind every tile, including the pages that are created outside the generic
    // descriptor list (request failures, device probe).
    for (const tile of host.querySelectorAll("[data-om-diag]")) {
      if (tile.dataset.bound) continue;
      tile.dataset.bound = "1";
      tile.onclick = () => { location.hash = "om-" + tile.dataset.omDiag; };
    }
  }
  ommegaDiagEnsurePages();
  void ommegaDiagRefreshMaster();
}


function ommegaDiagEnsureErrorsPage() {
  const anchor = document.getElementById("om-settings");
  if (!anchor || document.getElementById("om-diag-errors")) return;
  const section = document.createElement("section");
  section.id = "om-diag-errors";
  section.className = "om-view";
  section.hidden = true;
  section.setAttribute("aria-label", ommegaDiagT("请求异常", "Request failures"));
  section.innerHTML = "<div class=\"om-page-heading\"><h1>" +
    ommegaDiagEsc(ommegaDiagT("请求异常", "Request failures")) + "</h1><p>" +
    ommegaDiagEsc(ommegaDiagT("按应用列出最近的链路级失败（仅应用层，隐藏 keystore/system 等系统身份）",
      "Link-level failures per app (app layer only; system identities such as keystore are hidden)")) + "</p></div>" +
    "<section class=\"panel settings-group\">" +
    "<button type=\"button\" class=\"om-button secondary\" id=\"om-diag-errors-run\">" +
    ommegaDiagEsc(ommegaDiagT("重新扫描", "Scan again")) + "</button>" +
    "<button type=\"button\" class=\"secondary-button\" id=\"om-diag-errors-copy\">" +
    ommegaDiagEsc(ommegaDiagT("复制摘要", "Copy summary")) + "</button>" +
    "<div id=\"om-diag-errors-out\"></div>" +
    "<p class=\"note\" id=\"om-diag-errors-copy-note\" role=\"status\"></p></section>";
  anchor.after(section);
  document.getElementById("om-diag-errors-run").onclick = () =>
    void ommegaDiagRenderErrors(document.getElementById("om-diag-errors-out"));
  document.getElementById("om-diag-errors-copy").onclick = () => {
    const target = document.getElementById("om-diag-errors-out");
    const text = (target && target.innerText ? target.innerText : "").trim();
    const report = document.getElementById("om-diag-errors-copy-note");
    const done = ok => { if (report) report.textContent = ok
      ? ommegaDiagT("已复制到剪贴板。", "Copied to the clipboard.")
      : ommegaDiagT("复制失败，请长按文本手动复制。", "Copy failed; long-press the text instead."); };
    try {
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(text).then(() => done(true), () => done(false));
        return;
      }
    } catch {}
    try {
      const area = document.createElement("textarea");
      area.value = text; area.style.position = "fixed"; area.style.opacity = "0";
      document.body.appendChild(area); area.select();
      const ok = document.execCommand("copy");
      area.remove(); done(ok);
    } catch { done(false); }
  };
}



// ------------------------------------------------------- native in-page probe
// Runs entirely inside the WebUI through the root bridge: no APK launch, no
// external app required. Each row is a problem, a result and an advice.
async function ommegaDiagNativeProbe() {
  const response = await ommegaReadOnly(["set +e",
    'M=/data/adb/modules/ommega', 'D=/data/adb/ommega/ommegadata',
    'echo "==module"', 'grep -E "^(version|versionCode)=" "$M/module.prop" 2>/dev/null',
    'echo "==services"', 'service check android.security.keymint 2>/dev/null', 'service check android.security.keystore 2>/dev/null',
    'echo "==keybox"', 'ls -l /data/misc/keystore/ommega/keybox.xml 2>/dev/null | wc -l',
    'grep -c "<Certificate" /data/misc/keystore/ommega/keybox.xml 2>/dev/null',
    'echo "==remote"', 'grep -E "^(url|device_id|remote|tls_insecure):" "$D/config" 2>/dev/null',
    'echo "==health"', 'cat "$D/remote-health.json" 2>/dev/null; echo',
    'P=/data/misc/keystore/ommega/data',
    'mode=$(cat "$P/relay-mode" 2>/dev/null) || mode=',
    'printf "==mode\\n%s\\n" "$mode"',
    'case "$mode" in',
    'remote) echo "==mask"; cat "$P/cpu-mask.conf" 2>/dev/null; echo ;;',
    'local) echo "==local-mask"; cat "$P/local-device-props.conf" 2>/dev/null; echo; echo "==local-profile"; cat "$P/local-device-profile.conf" 2>/dev/null; echo ;;',
    'esac',
    'echo "==zygisk"', 'ls "$M/zygisk" 2>/dev/null | head -n 3',
    'echo "==soter"', '[ -f /data/adb/ommega/soterta/enabled ] && echo on || echo off',
    'echo "==cap-status"',
    'C="$M/libs/arm64-v8a/ommega-capability-policy"; [ -x "$C" ] || C="$M/libs/x86_64/ommega-capability-policy"',
    '[ -x "$C" ] && "$C" status 2>/dev/null; echo',
    'echo "==errors"',
    'grep -a "Error::Km(ErrorCode(-" "$D/logs/keymint.log" 2>/dev/null | sed -n "s/.*for AppUid(\\([0-9]*\\)).*/\\1/p" | awk \'$1>=10000\' | wc -l'].join("\n"));
  const lines = String((response && response.stdout) || "").split("\n");
  const pick = prefix => {
    const start = lines.indexOf("==" + prefix);
    if (start < 0) return [];
    const out = [];
    for (let i = start + 1; i < lines.length && !lines[i].startsWith("=="); i++) if (lines[i].trim()) out.push(lines[i].trim());
    return out;
  };
  const items = [];
  const push = (ok, zh, en, adviceZh, adviceEn) => items.push({ok, zh, en, adviceZh, adviceEn});

  const version = (pick("module")[0] || "unknown").replace("version=", "");
  push(version !== "unknown", "模块版本：" + version, "Module: " + version,
    "模块信息缺失，请重新安装完整模块", "Module metadata is missing; reinstall the full module");

  const services = pick("services");
  const keymintUp = services.some(line => line.includes("keymint") && line.includes("found"));
  push(keymintUp, keymintUp ? "KeyMint 服务在运行" : "KeyMint 服务未响应",
    keymintUp ? "KeyMint service is running" : "KeyMint service is not responding",
    "重启模块或设备后重试", "Restart the module or the device and retry");

  const keyboxCount = Number(pick("keybox")[1] || 0);
  push(keyboxCount > 0, "Keybox 证书数：" + keyboxCount,
    "Keybox certificates: " + keyboxCount,
    "未导入 keybox 或文件损坏；在「自动化 → Keybox 导入」中重新导入",
    "No keybox or a corrupt file; re-import under Automation → Keybox");

  const remote = pick("remote").join(" ");
  const relayOn = /remote: true/.test(remote);
  push(true, relayOn ? "中继模式已启用" : "本地模式", relayOn ? "Relay mode enabled" : "Local mode",
    relayOn ? "如需本地出证，请关闭中继" : "Enable the relay if remote certificate chains are expected",
    relayOn ? "Turn the relay off for purely local certificates" : "Enable the relay if remote chains are expected");

  const health = pick("health").join(" ");
  const verdict = /"last_verdict":"ok"/.test(health) ? "ok" : /"last_verdict":"error"/.test(health) ? "error" : "unknown";
  push(verdict !== "error", "中继最近往返：" + verdict, "Relay last verdict: " + verdict,
    "检查服务器地址、设备 ID 与 token，再确认 B 端在线", "Check the server URL, device id and token, then confirm B is online");

  items.push(...ommegaDiagSplItems(await ommegaDiagRead(OMMEGA_DIAG_SPL_FILE)));

  const propertyMode = pick("mode").join("\n").trim();
  if (propertyMode !== "remote" && propertyMode !== "local") {
    push(null, "设备属性模式：未发布或无法识别", "Device property mode: unpublished or unrecognized",
      "模式未知时不读取任何属性配置", "No property config is trusted while the mode is unknown");
  } else if (propertyMode === "remote") {
    const mask = pick("mask").join(" ");
    const maskOn = /enabled=true/.test(mask);
    push(true, maskOn ? "设备属性视图已启用" : "设备属性视图未启用",
      maskOn ? "Device property view enabled" : "Device property view disabled",
      maskOn ? "若应用仍读到本机身份，检查 Zygisk 是否注入" : "Enable it for apps that validate device identity",
      maskOn ? "If an app still sees the host identity, check Zygisk injection" : "Enable it for apps that validate device identity");
  } else {
    const localMask = pick("local-mask").join(" ");
    const localMaskOn = /enabled=true/.test(localMask);
    push(true, localMaskOn ? "本机设备属性视图已启用" : "本机设备属性视图未启用",
      localMaskOn ? "Local device property view enabled" : "Local device property view disabled",
      localMaskOn ? "若应用仍读到本机制造商，检查 Zygisk 是否注入" : "为需要校验制造商的应用启用它",
      localMaskOn ? "If an app still sees the host manufacturer, check Zygisk injection" : "Enable it for apps that validate the manufacturer");
    const localProfile = pick("local-profile");
    const manufacturer = (localProfile.find(line => line.startsWith("manufacturer=")) || "").slice(13);
    push(!!manufacturer, manufacturer ? "Keybox 制造商：" + manufacturer : "Keybox 制造商不可用",
      manufacturer ? "Keybox manufacturer: " + manufacturer : "Keybox manufacturer unavailable",
      "导入包含 RKP 制造商信息的 keybox 后重试", "Import a keybox whose RKP certificate carries manufacturer information");
  }

  // Read the directory directly: a section header can be swallowed when a
  // previous command prints without a trailing newline.
  const zygiskListing = await ommegaReadOnly("ls /data/adb/modules/ommega/zygisk 2>/dev/null | head -n 5");
  const zygisk = String((zygiskListing && zygiskListing.stdout) || "").trim().length > 0;
  push(zygisk, zygisk ? "Zygisk 库存在" : "缺少 Zygisk 库",
    zygisk ? "Zygisk library present" : "Zygisk library missing",
    "设备属性伪装依赖 Zygisk，请启用 Zygisk 后重启", "Property masking needs Zygisk; enable it and reboot");

  const soter = (pick("soter")[0] || "off") === "on";
  push(true, soter ? "SOTER 软件 TA 已接管" : "SOTER 使用原厂 HAL",
    soter ? "SOTER software TA active" : "SOTER uses the stock HAL",
    soter ? "如本地完整性检查失败，可关闭接管" : "Enable takeover if local integrity checks fail",
    soter ? "Disable takeover if local integrity checks fail" : "Enable takeover if local integrity checks fail");

  // Live StrongBox deep-mask state from `ommega-capability-policy status`: the
  // HAL row compares the boot record with the current ServiceManager registry.
  let capStatus = null;
  try { capStatus = JSON.parse(pick("cap-status").join(" ") || "null"); } catch {}
  const capHal = capStatus && capStatus.hal && typeof capStatus.hal === "object" ? capStatus.hal : null;
  if (capHal && capStatus.mounted && capStatus.mounted.strongbox) {
    const vintf = capStatus.vintf && typeof capStatus.vintf === "object" ? capStatus.vintf : {};
    const vintfCount = Array.isArray(vintf.overlaid_vintf) ? vintf.overlaid_vintf.length : 0;
    const halState = typeof capHal.state === "string" ? capHal.state : "unknown";
    const svcTag = typeof capHal.service === "string" && capHal.service ? " (" + capHal.service + ")" : "";
    const reason = typeof capHal.reason === "string" ? capHal.reason : "";
    const verifiedStop = halState === "stopped" && capHal.strongbox_registered === false;
    if ((verifiedStop || halState === "not_present") && vintf.declared_on_disk !== true) {
      push(true,
        "StrongBox 深度隐藏：" + (verifiedStop ? "HAL 已停用" + svcTag : "无 StrongBox HAL") + " · VINTF 覆盖 " + vintfCount + " 项",
        "StrongBox deep mask: " + (verifiedStop ? "HAL stopped" + svcTag : "no StrongBox HAL") + " · " + vintfCount + " VINTF overlay(s)",
        "", "");
    } else if (halState === "hal_stop_disabled") {
      push(null,
        "StrongBox HAL 停用未开启（ServiceManager 仍列出 StrongBox）",
        "StrongBox HAL stop is off (ServiceManager still lists StrongBox)",
        "可在「设置 → 系统能力屏蔽」开启“同时停用 StrongBox HAL”，重启后生效",
        "Enable \"Also stop StrongBox HAL\" in Settings → System capability mask and restart");
    } else if (halState === "waiting_unlock") {
      push(null,
        "StrongBox HAL 等待首次解锁后停用" + svcTag,
        "StrongBox HAL stop waits for the first unlock" + svcTag,
        "解锁设备后会自动继续", "Continues automatically after the device is unlocked");
    } else if (halState === "skipped_unsafe" || halState === "unsafe") {
      push(null,
        "StrongBox HAL 未停用（安全闸门跳过" + svcTag + "）" + (reason ? "：" + reason : ""),
        "StrongBox HAL kept running (safety gate skipped" + svcTag + ")" + (reason ? ": " + reason : ""),
        "无法证明 StrongBox HAL 可安全停用，仅保留系统声明与 Keystore2 拦截",
        "Safe StrongBox HAL stop could not be proven; feature and Keystore2 masking remain active");
    } else if (verifiedStop || halState === "not_present") {
      push(false,
        "StrongBox VINTF 声明仍可见" + svcTag,
        "StrongBox VINTF declaration still visible" + svcTag,
        "VINTF 覆盖未在当前挂载视图生效，请确认模块管理器支持 vendor/odm 分区挂载",
        "The VINTF overlay is not effective in the current mount view; confirm the module manager mounts vendor/odm");
    } else {
      push(false,
        "StrongBox HAL 状态异常：" + halState + svcTag + (reason ? " · " + reason : ""),
        "StrongBox HAL state: " + halState + svcTag + (reason ? " · " + reason : ""),
        "在「设置 → 系统能力屏蔽」查看详情，必要时确认模块挂载后重启",
        "Check Settings → System capability mask, confirm module mounting and restart if needed");
    }
  }

  const errors = Number(pick("errors")[0] || 0);
  push(errors === 0, "近期密钥链路错误：" + errors, "Recent key-link errors: " + errors,
    "打开「请求异常」查看具体应用与原因", "Open Request failures to see the app and reason");

  return items;
}

function ommegaDiagRenderNativeProbe(target, items) {
  const bad = items.filter(item => item.ok === false);
  const passed = items.filter(item => item.ok === true).length;
  const unknown = items.filter(item => item.ok == null && !item.informational).length;
  const head = "<p class=\"note\">" + ommegaDiagEsc(ommegaDiagT(
    "通过 " + passed + " 项，需要关注 " + bad.length + " 项，未知 " + unknown + " 项",
    "Passed " + passed + ", " + bad.length + " need attention, " + unknown + " unknown")) + "</p>";
  const rows = items.map(item => {
    const title = ommegaDiagT(item.zh, item.en);
    const advice = ommegaDiagT(item.adviceZh, item.adviceEn);
    const hint = item.ok === true || item.informational || (!item.adviceZh && !item.adviceEn) ? "" : "<span>" + ommegaDiagEsc(ommegaDiagT("建议：", "Advice: ") + advice) + "</span>";
    return "<li class=\"om-diag-row\"><div class=\"om-diag-row-body\"><strong>" +
      ommegaDiagItemMark(item) + ommegaDiagEsc(title) + "</strong>" + hint + "</div></li>";
  }).join("");
  target.innerHTML = head + "<ul class=\"om-diag-list\">" + rows + "</ul>";
}

async function ommegaDiagRunNativeProbe() {
  const target = document.getElementById("om-diag-probe-out");
  if (!target) return;
  target.textContent = ommegaDiagT("检查中…", "Checking…");
  ommegaDiagRenderNativeProbe(target, await ommegaDiagNativeProbe());
}


// Optional AProbe app: install on demand and enable its property view.
// Authentication signing uses the normal default or the user's app override.
const OMMEGA_DIAG_PROBE_APK = "/data/adb/modules/ommega/probe/a-probe.apk";
const OMMEGA_DIAG_ROTATION = "/data/adb/ommega/ommegadata/data/log-rotation.conf";
const OMMEGA_DIAG_SOTER_DEBUG = "/data/adb/ommega/soterta/debug";

async function ommegaDiagProbeInstalled() {
  const response = await ommegaReadOnly("pm list packages " + OMMEGA_DIAG_PROBE_PKG + " 2>/dev/null");
  return String((response && response.stdout) || "").indexOf("package:" + OMMEGA_DIAG_PROBE_PKG) >= 0;
}

async function ommegaDiagConfigureProbePolicy() {
  const mode = await ommegaRefreshRelayMode();
  if (mode !== "remote" && mode !== "local") throw new Error("Device property mode unavailable");
  const local = mode === "local";
  const state = await (local ? ommegaLocalPropsRead() : ommegaCpuRead());
  const config = {enabled:true, packages:[...new Set([...state.config.packages, OMMEGA_DIAG_PROBE_PKG])]};
  const payload = {expected:state.original, replacement:ommegaCpuText(config)};
  const response = await _(local ? ommegaLocalPropsCommand("local-write", payload) : ommegaCpuCommand("write", payload));
  if (Number(response?.errno) !== 0) throw new Error(response?.stderr || "Could not save property scope");
  return mode;
}

async function ommegaDiagInstallProbe() {
  const target = document.getElementById("om-diag-probe-out");
  const show = text => { if (target) target.textContent = text; };
  show(ommegaDiagT("安装中…", "Installing…"));
  try {
    const present = await ommegaReadOnly("test -f '" + OMMEGA_DIAG_PROBE_APK + "' && echo yes || echo no");
    if (String((present && present.stdout) || "").indexOf("yes") < 0) {
      show(ommegaDiagT("模块内没有探针安装包（probe/a-probe.apk），请安装完整模块。",
        "The module does not contain probe/a-probe.apk; install the full module."));
      return;
    }
    let result = await _("pm install -r '" + OMMEGA_DIAG_PROBE_APK + "' 2>&1");
    let output = String((result && (result.stdout || result.stderr)) || "");
    if (/INCONSISTENT_CERTIFICATES|UPDATE_INCOMPATIBLE/i.test(output)) {
      // A probe signed with another key (for example the previous debug build)
      // cannot be upgraded in place; its data is only a result file.
      await _("pm uninstall " + OMMEGA_DIAG_PROBE_PKG);
      result = await _("pm install '" + OMMEGA_DIAG_PROBE_APK + "' 2>&1");
      output = String((result && (result.stdout || result.stderr)) || "");
    }
    const probePolicyMode = await ommegaDiagConfigureProbePolicy();
    await ommegaDiagUpdateProbeButtons();
    if (await ommegaDiagProbeInstalled()) {
      show(ommegaDiagT(probePolicyMode === "local" ? "AProbe 已安装，并已加入「设备属性」。" : "AProbe 已安装，并已加入「CPU 与设备属性」。",
        probePolicyMode === "local" ? "AProbe installed and added to Device properties." : "AProbe installed and added to CPU/device properties."));
    } else {
      show(ommegaDiagT("安装失败：", "Install failed: ") + output.replace(/\s+/g, " ").slice(0, 160));
    }
  } catch (error) {
    show(ommegaDiagT("安装失败：", "Install failed: ") + String(error).slice(0, 160));
  }
}

async function ommegaDiagLaunchProbe() {
  await _("am force-stop " + OMMEGA_DIAG_PROBE_PKG);
  await _("am start -n " + OMMEGA_DIAG_PROBE_ACTIVITY);
}

async function ommegaDiagUpdateProbeButtons() {
  const installed = await ommegaDiagProbeInstalled();
  const install = document.getElementById("om-diag-probe-install");
  const launch = document.getElementById("om-diag-probe-launch");
  const read = document.getElementById("om-diag-probe-read");
  if (install) install.hidden = installed;
  if (launch) launch.hidden = !installed;
  if (read) read.hidden = !installed;
}

function ommegaDiagEnsureProbePage() {
  const anchor = document.getElementById("om-settings");
  if (!anchor || document.getElementById("om-diag-probe")) return;
  const section = document.createElement("section");
  section.id = "om-diag-probe";
  section.className = "om-view";
  section.hidden = true;
  section.setAttribute("aria-label", ommegaDiagT("设备体检", "Device probe"));
  section.innerHTML = "<div class=\"om-page-heading\"><h1>" +
    ommegaDiagEsc(ommegaDiagT("设备体检", "Device probe")) + "</h1><p>" +
    ommegaDiagEsc(ommegaDiagT("在 WebUI 内直接检查，不跳转应用；每条给出问题、结果与建议",
      "Checks run inside the WebUI without launching an app; each row shows problem, result and advice")) + "</p></div>" +
    "<section class=\"panel settings-group\">" +
    "<div class=\"om-diag-actions\">" +
    "<button type=\"button\" class=\"primary-button\" id=\"om-diag-probe-run\">" +
    ommegaDiagEsc(ommegaDiagT("重新检查", "Run checks")) + "</button>" +
    "<button type=\"button\" class=\"secondary-button\" id=\"om-diag-probe-install\">" +
    ommegaDiagEsc(ommegaDiagT("安装 AProbe（可选）", "Install AProbe (optional)")) + "</button>" +
    "<button type=\"button\" class=\"secondary-button\" id=\"om-diag-probe-launch\" hidden>" +
    ommegaDiagEsc(ommegaDiagT("执行 AProbe 检测", "Run AProbe checks")) + "</button>" +
    "<button type=\"button\" class=\"secondary-button\" id=\"om-diag-probe-read\" hidden>" +
    ommegaDiagEsc(ommegaDiagT("读取 AProbe 结果", "Read AProbe result")) + "</button>" +
    "</div><div id=\"om-diag-probe-out\"></div></section>";
  anchor.after(section);
  document.getElementById("om-diag-probe-run").onclick = () => void ommegaDiagRunNativeProbe();
  document.getElementById("om-diag-probe-install").onclick = () => void ommegaDiagInstallProbe();
  document.getElementById("om-diag-probe-launch").onclick = () => void ommegaDiagLaunchProbe();
  document.getElementById("om-diag-probe-read").onclick = () =>
    void ommegaDiagRenderProbe(document.getElementById("om-diag-probe-out"), {});
  void ommegaDiagUpdateProbeButtons();
}

function ommegaDiagRouteAllowed(view, unlocked) {
  return view === "diag-spl" || !String(view).startsWith("diag-") || !!unlocked;
}

function ommegaDiagRoute(view) {
  if (view === "overview") { void ommegaDiagRenderOverview(); return; }
  if (view === "diagnostics") { ommegaDiagInit(); return; }
  if (view === "diag-spl") {
    // This page only reads a published file; it does not need debug logging.
    ommegaDiagEnsurePages();
    void ommegaDiagLoad(OMMEGA_DIAG_PAGES.find(page => page.id === "diag-spl"));
    return;
  }
  if (view === "diag-probe") {
    ommegaDiagInit();
    ommegaDiagEnsureProbePage();
    void ommegaDiagRunNativeProbe();
    void ommegaDiagUpdateProbeButtons();
    return;
  }
  if (view === "diag-errors") {
    ommegaDiagInit();
    ommegaDiagEnsureErrorsPage();
    void ommegaDiagRenderErrors(document.getElementById("om-diag-errors-out"));
    return;
  }
  if (!view.startsWith("diag-")) return;
  // The tiles are hidden until the user reproduces the issue; a hand-typed hash
  // must not bypass that gate.
  if (!ommegaDiagRouteAllowed(view, ommegaDiagStoredUnlock())) {
    location.replace("#om-diagnostics");
    return;
  }
  const page = OMMEGA_DIAG_PAGES.find(item => item.id === view);
  if (!page) return;
  ommegaDiagInit();
  void ommegaDiagLoad(page);
}
// The glue is also loaded by headless tests without a DOM.
if (typeof window !== "undefined" && typeof location !== "undefined") {
  window.addEventListener("hashchange", () => {
    const hash = location.hash || "";
    ommegaDiagRoute(hash.startsWith("#om-") ? hash.slice(4) : "");
  });
}
if (typeof document !== "undefined" && typeof location !== "undefined") {
  // A parsed page runs this bundle at once. Route after the whole glue has
  // been evaluated: the overview path reads let/const state declared further
  // down, which is still uninitialised during evaluation.
  if (document.readyState !== "loading") Promise.resolve().then(() => ommegaDiagRoute((location.hash || "").replace("#om-", "")));
  else document.addEventListener("DOMContentLoaded", () => ommegaDiagRoute((location.hash || "").replace("#om-", "")));
}

if (typeof window !== "undefined") window.ommegaDiagRoute = ommegaDiagRoute;

// ------------------------------------------------- request error report
// Mirrors what a user sees as "it stopped working": link-level KeyMint
// failures such as -26/-33/-66, attributed to a package and explained in
// plain words instead of a numeric code.
const OMMEGA_DIAG_REASONS = {
  "-1":   ["未知错误", "Unknown error"],
  "-26":  ["用户未认证：指纹/密码没有绑定到这次操作", "Not authenticated: biometric did not authorize this operation"],
  "-28":  ["操作句柄已失效", "Operation handle is no longer valid"],
  "-30":  ["校验失败：签名或证书内容不一致", "Verification failed: signature or certificate mismatch"],
  "-33":  ["密钥数据无效：密钥被重置或不再属于该设备", "Invalid key blob: key was reset or does not belong to this device"],
  "-38":  ["参数无效", "Invalid argument"],
  "-66":  ["无法证明设备 ID：请求的身份与中继设备不匹配", "Cannot attest device ids: requested identity does not match the relay device"],
  "-68":  ["该硬件类型不可用（例如 StrongBox 被屏蔽）", "Hardware type unavailable (for example StrongBox is masked)"]
};

function ommegaDiagReason(code) {
  const entry = OMMEGA_DIAG_REASONS[String(code)];
  return entry ? ommegaDiagT(entry[0], entry[1]) : ommegaDiagT("错误码 " + code, "Error code " + code);
}

let ommegaDiagAppInfoCache = {at: 0, map: new Map()};

function ommegaDiagAppInfo() {
  if (Date.now() - ommegaDiagAppInfoCache.at < 10000) return ommegaDiagAppInfoCache.map;
  const info = new Map();
  for (const card of document.querySelectorAll("#apps-list .card[data-package]")) {
    const pkg = card.getAttribute("data-package");
    if (!pkg) continue;
    const nameNode = card.querySelector(".app-name");
    let label = "";
    if (nameNode) {
      const clone = nameNode.cloneNode(true);
      clone.querySelectorAll(".om-app-badges, .om-cert-count, .om-soter-count").forEach(node => node.remove());
      label = (clone.textContent || "").trim();
    }
    // The app list loads icons lazily, so reuse the KernelSU icon scheme instead
    // of whatever src the card happens to carry at this moment.
    const icon = card.querySelector("img.app-icon")?.getAttribute("src") || (pkg ? "ksu://icon/" + pkg : "");
    info.set(pkg, {label, icon});
  }
  return info;
}

let ommegaDiagHiddenSystem = 0;
const ommegaDiagCache = new Map();
const OMMEGA_DIAG_TTL = 8000;

// Shell reads are expensive (multi-MB logs, package manager). Serve the last
// answer instantly and refresh only when it is stale.
async function ommegaDiagCached(key, command, ttl = OMMEGA_DIAG_TTL) {
  const hit = ommegaDiagCache.get(key);
  if (hit && Date.now() - hit.at < ttl) return hit.value;
  const value = await ommegaReadOnly(command);
  ommegaDiagCache.set(key, {at: Date.now(), value});
  return value;
}

// The overview card can hide failures already seen without touching the logs:
// it stores the newest log timestamp at clear time and shows only later ones.
const OMMEGA_DIAG_ERRORS_CLEARED_KEY = "ommega.diag.errors.clearedAt";
var ommegaDiagErrorStats = {latest: "", cleared: 0};
function ommegaDiagErrorsClearedAt() {
  try { return localStorage.getItem(OMMEGA_DIAG_ERRORS_CLEARED_KEY) || ""; } catch { return ""; }
}
function ommegaDiagStoreErrorsClearedAt(value) {
  try {
    value ? localStorage.setItem(OMMEGA_DIAG_ERRORS_CLEARED_KEY, value)
      : localStorage.removeItem(OMMEGA_DIAG_ERRORS_CLEARED_KEY);
  } catch {}
}
// Log stamps are "YYYY-MM-DD HH:MM:SS", so string order is time order.
function ommegaDiagFilterCleared(entries, clearedAt) {
  if (!clearedAt) return entries;
  return entries.filter(entry => entry.ts && entry.ts > clearedAt);
}

const OMMEGA_DIAG_UID_KEY = "ommega.diag.uidmap";
let ommegaDiagUidMap = (() => {
  try {
    const raw = localStorage.getItem(OMMEGA_DIAG_UID_KEY);
    if (raw) {
      const saved = JSON.parse(raw);
      if (saved && Array.isArray(saved.entries) && Date.now() - Number(saved.at || 0) < 86400000) {
        return {at: Number(saved.at), map: new Map(saved.entries)};
      }
    }
  } catch {}
  return {at: 0, map: new Map()};
})();

function ommegaDiagPersistUidMap() {
  try {
    localStorage.setItem(OMMEGA_DIAG_UID_KEY, JSON.stringify({
      at: ommegaDiagUidMap.at, entries: [...ommegaDiagUidMap.map.entries()]
    }));
  } catch {}
}

// One package can own several uids (for example GMS uses 10120 and an isolated
// 99910120). Parse the whole list so every uid maps back to its package.
function ommegaDiagParsePackageUids(text) {
  const map = new Map();
  for (const line of String(text || "").split("\n")) {
    const match = /^package:(\S+) uid:([0-9,]+)$/.exec(line.trim());
    if (!match) continue;
    for (const uid of match[2].split(",")) map.set(uid.trim(), match[1]);
  }
  return map;
}

async function ommegaDiagUidPackages(uids) {
  const stale = Date.now() - ommegaDiagUidMap.at > 300000;
  if (stale) ommegaDiagUidMap = {at: 0, map: new Map()};
  if (stale || uids.some(uid => !ommegaDiagUidMap.map.get(uid))) {
    const response = await ommegaReadOnly("pm list packages -U 2>/dev/null");
    const parsed = ommegaDiagParsePackageUids((response && response.stdout) || "");
    for (const [uid, pkg] of parsed) ommegaDiagUidMap.map.set(uid, pkg);
    ommegaDiagUidMap.at = Date.now();
    for (const uid of uids) if (!ommegaDiagUidMap.map.has(uid)) ommegaDiagUidMap.map.set(uid, "");
    ommegaDiagPersistUidMap();
  }
  return ommegaDiagUidMap.map;
}

let ommegaDiagBridgeLabels = {at: 0, map: new Map()};

// Packages outside the managed app list still have a real label; ask the
// KernelSU bridge instead of showing a bare package name.
async function ommegaDiagPackageLabels(packages) {
  const wanted = packages.filter(pkg => pkg && !ommegaDiagBridgeLabels.map.get(pkg));
  if (!wanted.length) return ommegaDiagBridgeLabels.map;
  if (Date.now() - ommegaDiagBridgeLabels.at > 60000) {
    ommegaDiagBridgeLabels = {at: 0, map: new Map()};
  }
  try {
    if (typeof ksu !== "undefined" && ksu && typeof ksu.getPackagesInfo === "function") {
      const raw = await ksu.getPackagesInfo(JSON.stringify(packages.filter(Boolean)));
      for (const entry of JSON.parse(String(raw || "[]"))) {
        if (entry && entry.packageName) {
          ommegaDiagBridgeLabels.map.set(entry.packageName, entry.appLabel || "");
        }
      }
      ommegaDiagBridgeLabels.at = Date.now();
    }
  } catch {}
  return ommegaDiagBridgeLabels.map;
}

async function ommegaDiagCollectErrors(clearedAt = "") {
  const response = await ommegaReadOnly(["set +e",
    'L=/data/adb/ommega/ommegadata/logs',
    'echo "==keymint"',
    'for f in "$L"/keymint.log "$L"/keymint.log.*; do [ -f "$f" ] && tail -c 262144 "$f"; done | grep -a -E "Finish failed for AppUid|Error::Km\\(ErrorCode\\(-[0-9]+\\)\\) for AppUid|failing .* request" | tail -n 120',
    'echo "==injector"',
    'for f in "$L"/injector.log "$L"/injector.log.*; do [ -f "$f" ] && tail -c 131072 "$f"; done | grep -a -E "failed for uid=[0-9]+" | tail -n 80'].join("\n"));
  const text = String((response && response.stdout) || "");
  const lines = text.split("\n");
  const entries = [];
  const uids = new Set();
  ommegaDiagHiddenSystem = 0;
  let section = "";
  let stamp = "";
  let attributedUid = "";
  for (const line of lines) {
    if (line.startsWith("==")) { section = line.slice(2); continue; }
    const time = /^(\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2})/.exec(line);
    if (time) stamp = time[1];
    if (section === "keymint") {
      if (/failing .* request/.test(line)) attributedUid = "";
      for (const found of line.matchAll(/for AppUid\((\d+)\)/g)) {
        if (ommegaDiagIsAppUid(found[1])) attributedUid = found[1];
      }
      const match = /Error::Km\(ErrorCode\((-?\d+)\)\) for AppUid\((\d+)\)/.exec(line);
      if (match) {
        // AID 1017 is the keystore proxy; the requesting app is named on the
        // preceding "failed for AppUid(N)" line of the same failure block.
        const owner = ommegaDiagIsAppUid(match[2]) ? match[2] : attributedUid;
        if (!owner) { ommegaDiagHiddenSystem++; continue; }
        entries.push({code: match[1], uid: owner, ts: stamp, source: "keymint"}); uids.add(owner);
      }
    } else if (section === "injector") {
      const code = /ServiceSpecific\((-?\d+)\)/.exec(line);
      const uid = /uid=(\d+)/.exec(line);
      if (code && uid && Number(code[1]) < 0) {
        if (!ommegaDiagIsAppUid(uid[1])) { ommegaDiagHiddenSystem++; continue; }
        entries.push({code: code[1], uid: uid[1], ts: stamp, source: "injector"}); uids.add(uid[1]);
      }
    }
  }
  ommegaDiagErrorStats = {
    latest: entries.reduce((max, entry) => entry.ts > max ? entry.ts : max, ""), cleared: 0
  };
  const visible = ommegaDiagFilterCleared(entries, clearedAt);
  ommegaDiagErrorStats.cleared = entries.length - visible.length;
  uids.clear();
  for (const entry of visible) uids.add(entry.uid);
  if (!uids.size) return [];
  const byUid = await ommegaDiagUidPackages([...uids]);
  const appInfo = ommegaDiagAppInfo();
  const bridgeLabels = await ommegaDiagPackageLabels([...new Set([...byUid.values()].filter(Boolean))]);
  return ommegaDiagAggregateErrors(visible).slice(0, 12).map(entry => {
    const pkg = byUid.get(entry.uid) || "";
    // A package outside the enumerated app list still has a resolvable icon.
    const meta = appInfo.get(pkg) || {label: "", icon: pkg ? "ksu://icon/" + pkg : ""};
    return {
      code: entry.code, uid: entry.uid, ts: entry.ts, count: entry.count,
      pkg, label: meta.label || bridgeLabels.get(pkg) || "", icon: meta.icon
    };
  });
}

function ommegaDiagErrorRows(list) {
  return list.map(item => {
    const system = Number(item.uid) < 10000;
    const title = item.label || item.pkg || (system ? ommegaDiagT("系统进程", "System process") : ommegaDiagT("未知应用", "Unknown app"));
    const tail = item.pkg && item.pkg !== title ? " · " + item.pkg : (item.pkg ? "" : " · uid " + item.uid);
    const icon = item.icon
      ? "<span class=\"om-diag-icon-glass\"><img class=\"om-diag-icon\" src=\"" + ommegaDiagEsc(item.icon) + "\" alt=\"\"></span>"
      : "";
    const meta = [];
    if (item.count > 1) meta.push(ommegaDiagT("发生 " + item.count + " 次", "seen " + item.count + " times"));
    if (item.ts) meta.push(ommegaDiagT("最后 " + item.ts.slice(5), "last " + item.ts.slice(5)));
    const when = meta.length ? "<span class=\"om-diag-meta\">" + ommegaDiagEsc(meta.join(" · ")) + "</span>" : "";
    return "<li class=\"om-diag-row\">" + icon + "<div class=\"om-diag-row-body\"><strong>" +
      ommegaDiagEsc(ommegaDiagReason(item.code)) + "</strong><span>" +
      ommegaDiagEsc(title + tail) + "</span>" + when + "</div></li>";
  }).join("");
}

async function ommegaDiagRenderErrors(target, clearedAt = "") {
  if (!target) return [];
  // A re-read keeps the previous list on screen instead of flashing "Reading…".
  if (!target.childElementCount) target.textContent = ommegaDiagT("读取中…", "Reading…");
  const list = await ommegaDiagCollectErrors(clearedAt);
  const cleared = ommegaDiagErrorStats.cleared > 0
    ? "<p class=\"note\">" + ommegaDiagEsc(ommegaDiagT(
        "已清除 " + ommegaDiagErrorStats.cleared + " 条更早的记录（日志未删除）。",
        "Cleared " + ommegaDiagErrorStats.cleared + " earlier records (logs are kept).")) + "</p>"
    : "";
  const hidden = ommegaDiagHiddenSystem > 0
    ? "<p class=\"note\">" + ommegaDiagEsc(ommegaDiagT(
        "已隐藏 " + ommegaDiagHiddenSystem + " 条系统身份（keystore/system 等）记录，只显示应用层异常。",
        "Hid " + ommegaDiagHiddenSystem + " system-identity records (keystore/system); only app-level failures are shown.")) + "</p>"
    : "";
  target.innerHTML = (list.length
    ? "<ul class=\"om-diag-list\">" + ommegaDiagErrorRows(list) + "</ul>"
    : "<p class=\"note\">" + ommegaDiagEsc(ommegaDiagT("最近没有链路级错误。", "No link-level errors recorded recently.")) + "</p>") + cleared + hidden;
  return list;
}

function ommegaDiagUpdateErrorsAction(button, list, clearedAt) {
  if (!button) return;
  const restore = !list.length && !!clearedAt;
  button.hidden = !list.length && !restore;
  button.dataset.mode = restore ? "restore" : "clear";
  button.textContent = restore ? ommegaDiagT("恢复", "Restore") : ommegaDiagT("清除", "Clear");
  button.title = restore
    ? ommegaDiagT("重新显示已清除的记录", "Show cleared records again")
    : ommegaDiagT("隐藏当前记录，只显示之后的新异常；日志不会删除", "Hide current records and show only newer failures; logs are kept");
}

// The shell and this glue both route on hashchange, so one navigation asks for
// the overview twice; share the read that is already running. `force` (the
// clear button) queues one more read after it with the new watermark.
let ommegaDiagOverviewRun = null, ommegaDiagOverviewAgain = false;
function ommegaDiagRenderOverview(force = false) {
  if (ommegaDiagOverviewRun) {
    if (force) ommegaDiagOverviewAgain = true;
    return ommegaDiagOverviewRun;
  }
  ommegaDiagOverviewRun = (async () => {
    do { ommegaDiagOverviewAgain = false; await ommegaDiagRenderOverviewOnce(); } while (ommegaDiagOverviewAgain);
  })().finally(() => { ommegaDiagOverviewRun = null; });
  return ommegaDiagOverviewRun;
}

async function ommegaDiagRenderOverviewOnce() {
  const host = document.getElementById("om-overview");
  if (!host) return;
  // The overview lays its panels out in a grid; joining that grid gives the card
  // the same gap as the others instead of sitting flush against it.
  const grid = host.querySelector(".dashboard-grid") || host;
  let card = document.getElementById("om-overview-errors");
  if (!card) {
    card = document.createElement("section");
    card.id = "om-overview-errors";
    card.className = "panel settings-group om-diag-overview-card";
    card.innerHTML = "<div class=\"group-header om-diag-overview-header\"><h2 class=\"group-heading\">" +
      ommegaDiagEsc(ommegaDiagT("最近请求异常", "Recent request failures")) + "</h2>" +
      "<button type=\"button\" class=\"text-button\" id=\"om-overview-errors-clear\" hidden></button></div>" +
      "<div id=\"om-overview-errors-body\"></div>";
    card.querySelector("#om-overview-errors-clear").addEventListener("click", async event => {
      const button = event.currentTarget;
      if (button.disabled) return;
      ommegaDiagStoreErrorsClearedAt(button.dataset.mode === "restore" ? "" : ommegaDiagErrorStats.latest);
      button.disabled = true;
      try { await ommegaDiagRenderOverview(true); } finally { button.disabled = false; }
    });
  }
  if (card.parentElement !== grid) grid.appendChild(card);
  const clearedAt = ommegaDiagErrorsClearedAt();
  const list = await ommegaDiagRenderErrors(document.getElementById("om-overview-errors-body"), clearedAt);
  ommegaDiagUpdateErrorsAction(document.getElementById("om-overview-errors-clear"), list, clearedAt);
}

// ------------------------------------------------------- device probe (AProbe)
const OMMEGA_DIAG_PROBE_ACTIVITY = 'aprobes.agap/aprobes.MainActivity';
const OMMEGA_DIAG_PROBE_HINTS = {
  A07: [['设备属性证明不可用','Device property attestation unavailable'],['把该应用加入「CPU 与设备属性」后重试，或关闭中继再测','Add this app to CPU/device properties and retry, or test without the relay']],
  A29: [['认证绑定参数没有写进证书','Authentication parameters missing from the certificate'],['确认使用最新模块；该问题影响银行类应用的证书校验','Install the latest module build; banks validate this certificate']],
  A30: [['同一参数下不同别名的证书策略不一致','Certificate policy differs between aliases'],['属于实现差异，请把结果反馈给开发者','Report this to the maintainer']],
  A31: [['KeyInfo 与证书的认证标志不一致','KeyInfo and certificate disagree on authentication'],['安装最新模块后重新检测','Re-run after installing the latest build']],
  A34: [['认证有效期与证书不一致','Authentication timeout differs from the certificate'],['安装最新模块后重新检测','Re-run after installing the latest build']],
  T04: [['中继模式存在明显时延差','Relay mode shows a measurable latency gap'],['属于中继固有特征；如应用超时可改用本地模式','Inherent to relaying; use local mode if apps time out']],
  E01: [['短摘要无法签名','Short raw digests cannot be signed'],['升级模块（2.3.1+ 已修复）','Upgrade the module (fixed in 2.3.1+)']],
  E02: [['P-521 摘要截断不正确','P-521 digest truncation is wrong'],['升级模块（2.3.1+ 已修复）','Upgrade the module (fixed in 2.3.1+)']],
  E03: [['P-384 不支持 SHA-1','P-384 rejects SHA-1'],['升级模块（2.3.1+ 已修复）','Upgrade the module (fixed in 2.3.1+)']],
  E04: [['签名可重复，行为与原生不同','Signatures repeat, unlike a stock device'],['升级模块（2.3.1+ 已修复）','Upgrade the module (fixed in 2.3.1+)']],
  PT01: [['StrongBox 声明与实际不一致','StrongBox is declared but unusable'],['开启「屏蔽 StrongBox」后重启，或关闭原生 StrongBox','Enable the StrongBox mask and reboot, or keep native StrongBox off']],
  PT02: [['无法按 NPCI 参数创建指纹密钥','Cannot create the NPCI fingerprint key'],['查看下方原始日志中的异常类型','Check the exception type in the raw log below']],
  PT03: [['密钥不在安全硬件中','The key is not inside secure hardware'],['开启「CPU 与设备属性」或检查中继模式','Enable CPU/device properties or check relay mode']],
  PT04: [['证书没有如实描述认证要求','The certificate misstates the authentication policy'],['升级模块后重新检测','Re-run after upgrading the module']],
  PT05: [['签名对象无法初始化','The signature object cannot be initialized'],['检查钥匙串服务是否被中断','Check whether the keystore service is interrupted']],
  PT06: [['指纹认证后签名失败','Signing fails after biometric authentication'],['把原始日志发给开发者定位','Send the raw log to the maintainer']]
};

function ommegaDiagProbeHint(id, fallbackZh, fallbackEn) {
  const entry = OMMEGA_DIAG_PROBE_HINTS[id];
  if (!entry) return [ommegaDiagT('需要关注：' + fallbackZh, 'Needs attention: ' + fallbackEn),
    ommegaDiagT('把这条结果发给开发者', 'Send this result to the maintainer')];
  return [ommegaDiagT(entry[0][0], entry[0][1]), ommegaDiagT(entry[1][0], entry[1][1])];
}

function ommegaDiagParseProbe(text) {
  const rows = [];
  for (const line of String(text || '').split('\n')) {
    if (!line.startsWith('RESULT|')) continue;
    const parts = line.split('|');
    if (parts.length < 5) continue;
    rows.push({ id: parts[1], status: parts[2], title: parts[3], detail: parts[4] });
  }
  return rows;
}

async function ommegaDiagReadProbe() {
  const response = await ommegaReadOnly("cat '" + OMMEGA_DIAG_PROBE_FILE + "' 2>/dev/null");
  return String((response && response.stdout) || '');
}

async function ommegaDiagRenderProbe(target, options) {
  if (!target) return;
  target.textContent = ommegaDiagT('读取中…', 'Reading…');
  let text = await ommegaDiagReadProbe();
  if (options && options.run) {
    await _('am force-stop ' + OMMEGA_DIAG_PROBE_PKG);
    await _('am start -n ' + OMMEGA_DIAG_PROBE_ACTIVITY);
    for (let i = 0; i < 40; i++) {
      await new Promise(r => setTimeout(r, 2000));
      text = await ommegaDiagReadProbe();
      if (text.indexOf('RESULT|') >= 0) break;
    }
  }
  const rows = ommegaDiagParseProbe(text);
  if (!rows.length) {
    target.innerHTML = '<p class="note">' + ommegaDiagEsc(ommegaDiagT('还没有体检结果。点击“运行体检”开始。', 'No probe result yet. Tap “Run probe” to start.')) + '</p>';
    return;
  }
  const issues = rows.filter(row => row.status === 'HIT' || row.status === 'ERROR');
  const head = '<p class="note">' + ommegaDiagEsc(ommegaDiagT('通过 ' + (rows.length - issues.length) + ' 项，需要关注 ' + issues.length + ' 项', 'Passed ' + (rows.length - issues.length) + ', ' + issues.length + ' need attention')) + '</p>';
  const cards = issues.map(row => {
    const hint = ommegaDiagProbeHint(row.id, row.title, row.title);
    return '<li><strong>' + ommegaDiagEsc(row.id + ' · ' + hint[0]) + '</strong><br>' +
      ommegaDiagEsc(ommegaDiagT('结果：', 'Result: ') + row.title + ' — ' + String(row.detail || '').slice(0, 120)) + '<br>' +
      ommegaDiagEsc(ommegaDiagT('建议：', 'Advice: ') + hint[1]) + '</li>';
  }).join('');
  target.innerHTML = head + (issues.length ? '<ul class="om-diag-summary">' + cards + '</ul>'
    : '<p class="note">' + ommegaDiagEsc(ommegaDiagT('未发现需要关注的项目。', 'Nothing needs attention.')) + '</p>');
}

// Android app uids start at 10000; everything below is a system identity such
// as keystore (1017) or system (1000) and is not actionable for the user.
function ommegaDiagIsAppUid(uid) { return Number(uid) >= 10000; }

// One row per app+code, carrying how often it happened and when it last did.
function ommegaDiagAggregateErrors(entries) {
  const map = new Map();
  for (const entry of entries) {
    const key = entry.code + "|" + entry.uid;
    const current = map.get(key);
    if (current) {
      current.count += 1;
      if (entry.ts) current.ts = entry.ts;
    } else {
      map.set(key, {code: entry.code, uid: entry.uid, ts: entry.ts || "", count: 1});
    }
  }
  return [...map.values()].sort((left, right) => String(right.ts).localeCompare(String(left.ts)));
}
