# Review probes (Singular 4.3.2, cross-check tool only)

Raw output of the probes in `review-evaluation.md`. Programs generated from `tools/equation-benchmark/families.mjs --singular` by a scratch script: each system modulo 32003 and 1000003, affine (`dp`) and homogenized with h last (`homog(I, h)`, `dp`).

## The counterexample

```
ring R = 0, (x,t), lp;
ideal I = 5*x^2-6*x+1, t-x;
ideal S = x-t, t-1;
print("I in S: " + string(size(reduce(I, std(S))) == 0));
print("vdim Q[x]/I = " + string(vdim(std(I))) + ", vdim Q[x]/S = " + string(vdim(std(S))));
ring R5 = 5, (x,t), lp;
ideal I = 5*x^2-6*x+1, t-x;
print("I mod 5 basis: " + string(std(I)) + ", vdim " + string(vdim(std(I))));
ring Q2 = 0, (x,y), dp;
ideal J = y-2*x, y-7*x-1;
print("second example over Q: vdim " + string(vdim(std(J))));
ring F5 = 5, (x,y), dp;
ideal J = y-2*x, y-7*x-1;
print("second example mod 5: basis " + string(std(J)));
quit;
```

```
I in S: 1
vdim Q[x]/I = 2, vdim Q[x]/S = 1
I mod 5 basis: t-1,x-t, vdim 1
second example over Q: vdim 1
second example mod 5: basis 1
```

## Homogenized systems

```
bacillus: p=32003 affine_dim=0 affine_vdim=44 hom_dim=5 hom_mult=4 infinity_dim=5 infinity_mult=4 p=1000003 affine_dim=0 affine_vdim=44 hom_dim=5 hom_mult=4 infinity_dim=5 infinity_mult=4 
boon: p=32003 affine_dim=0 affine_vdim=8 hom_dim=3 hom_mult=16 infinity_dim=3 infinity_mult=8 p=1000003 affine_dim=0 affine_vdim=8 hom_dim=3 hom_mult=16 infinity_dim=3 infinity_mult=8 
chandra-4: p=32003 affine_dim=0 affine_vdim=8 hom_dim=1 hom_mult=16 infinity_dim=1 infinity_mult=4 p=1000003 affine_dim=0 affine_vdim=8 hom_dim=1 hom_mult=16 infinity_dim=1 infinity_mult=4 
chandra-5: p=32003 affine_dim=0 affine_vdim=16 hom_dim=1 hom_mult=32 infinity_dim=1 infinity_mult=8 p=1000003 affine_dim=0 affine_vdim=16 hom_dim=1 hom_mult=32 infinity_dim=1 infinity_mult=8 
chandra-6: p=32003 affine_dim=0 affine_vdim=32 hom_dim=1 hom_mult=64 infinity_dim=1 infinity_mult=16 p=1000003 affine_dim=0 affine_vdim=32 hom_dim=1 hom_mult=64 infinity_dim=1 infinity_mult=16 
chandra-7: p=32003 affine_dim=0 affine_vdim=64 hom_dim=1 hom_mult=128 infinity_dim=1 infinity_mult=32 p=1000003 affine_dim=0 affine_vdim=64 hom_dim=1 hom_mult=128 infinity_dim=1 infinity_mult=32 
cyclic-4: p=32003 affine_dim=1 affine_vdim=-1 hom_dim=2 hom_mult=4 infinity_dim=1 infinity_mult=4 p=1000003 affine_dim=1 affine_vdim=-1 hom_dim=2 hom_mult=4 infinity_dim=1 infinity_mult=4 
cyclic-5: p=32003 affine_dim=0 affine_vdim=70 hom_dim=1 hom_mult=120 infinity_dim=1 infinity_mult=10 p=1000003 affine_dim=0 affine_vdim=70 hom_dim=1 hom_mult=120 infinity_dim=1 infinity_mult=10 
cyclic-6: p=32003 affine_dim=0 affine_vdim=156 hom_dim=2 hom_mult=60 infinity_dim=2 infinity_mult=10 p=1000003 affine_dim=0 affine_vdim=156 hom_dim=2 hom_mult=60 infinity_dim=2 infinity_mult=10 
cyclic-7: p=32003 affine_dim=0 affine_vdim=924 hom_dim=2 hom_mult=392 infinity_dim=2 infinity_mult=56 p=1000003 affine_dim=0 affine_vdim=924 hom_dim=2 hom_mult=392 infinity_dim=2 infinity_mult=56 
d1: p=32003 affine_dim=0 affine_vdim=48 hom_dim=4 hom_mult=24 infinity_dim=4 infinity_mult=24 p=1000003 affine_dim=0 affine_vdim=48 hom_dim=4 hom_mult=24 infinity_dim=4 infinity_mult=24 
eco-5: p=32003 affine_dim=0 affine_vdim=8 hom_dim=3 hom_mult=2 infinity_dim=3 infinity_mult=1 p=1000003 affine_dim=0 affine_vdim=8 hom_dim=3 hom_mult=2 infinity_dim=3 infinity_mult=1 
eco-6: p=32003 affine_dim=0 affine_vdim=16 hom_dim=4 hom_mult=2 infinity_dim=4 infinity_mult=1 p=1000003 affine_dim=0 affine_vdim=16 hom_dim=4 hom_mult=2 infinity_dim=4 infinity_mult=1 
eco-7: p=32003 affine_dim=0 affine_vdim=32 hom_dim=5 hom_mult=2 infinity_dim=5 infinity_mult=1 p=1000003 affine_dim=0 affine_vdim=32 hom_dim=5 hom_mult=2 infinity_dim=5 infinity_mult=1 
eco-8: p=32003 affine_dim=0 affine_vdim=64 hom_dim=6 hom_mult=2 infinity_dim=6 infinity_mult=1 p=1000003 affine_dim=0 affine_vdim=64 hom_dim=6 hom_mult=2 infinity_dim=6 infinity_mult=1 
heart: p=32003 affine_dim=0 affine_vdim=4 hom_dim=4 hom_mult=4 infinity_dim=4 infinity_mult=4 p=1000003 affine_dim=0 affine_vdim=4 hom_dim=4 hom_mult=4 infinity_dim=4 infinity_mult=4 
ipp: p=32003 affine_dim=0 affine_vdim=64 hom_dim=2 hom_mult=32 infinity_dim=2 infinity_mult=16 p=1000003 affine_dim=0 affine_vdim=64 hom_dim=2 hom_mult=32 infinity_dim=2 infinity_mult=16 
katsura-3: p=32003 affine_dim=0 affine_vdim=8 hom_dim=1 hom_mult=8 infinity_dim=0 infinity_mult=8 p=1000003 affine_dim=0 affine_vdim=8 hom_dim=1 hom_mult=8 infinity_dim=0 infinity_mult=8 
katsura-4: p=32003 affine_dim=0 affine_vdim=16 hom_dim=1 hom_mult=16 infinity_dim=0 infinity_mult=16 p=1000003 affine_dim=0 affine_vdim=16 hom_dim=1 hom_mult=16 infinity_dim=0 infinity_mult=16 
katsura-5: p=32003 affine_dim=0 affine_vdim=32 hom_dim=1 hom_mult=32 infinity_dim=0 infinity_mult=32 p=1000003 affine_dim=0 affine_vdim=32 hom_dim=1 hom_mult=32 infinity_dim=0 infinity_mult=32 
katsura-6: p=32003 affine_dim=0 affine_vdim=64 hom_dim=1 hom_mult=64 infinity_dim=0 infinity_mult=64 p=1000003 affine_dim=0 affine_vdim=64 hom_dim=1 hom_mult=64 infinity_dim=0 infinity_mult=64 
katsura-7: p=32003 affine_dim=0 affine_vdim=128 hom_dim=1 hom_mult=128 infinity_dim=0 infinity_mult=128 p=1000003 affine_dim=0 affine_vdim=128 hom_dim=1 hom_mult=128 infinity_dim=0 infinity_mult=128 
katsura-8: p=32003 affine_dim=0 affine_vdim=256 hom_dim=1 hom_mult=256 infinity_dim=0 infinity_mult=256 p=1000003 affine_dim=0 affine_vdim=256 hom_dim=1 hom_mult=256 infinity_dim=0 infinity_mult=256 
noon-3: p=32003 affine_dim=0 affine_vdim=21 hom_dim=1 hom_mult=27 infinity_dim=1 infinity_mult=3 p=1000003 affine_dim=0 affine_vdim=21 hom_dim=1 hom_mult=27 infinity_dim=1 infinity_mult=3 
noon-4: p=32003 affine_dim=0 affine_vdim=73 hom_dim=1 hom_mult=81 infinity_dim=1 infinity_mult=4 p=1000003 affine_dim=0 affine_vdim=73 hom_dim=1 hom_mult=81 infinity_dim=1 infinity_mult=4 
noon-5: p=32003 affine_dim=0 affine_vdim=233 hom_dim=1 hom_mult=243 infinity_dim=1 infinity_mult=5 p=1000003 affine_dim=0 affine_vdim=233 hom_dim=1 hom_mult=243 infinity_dim=1 infinity_mult=5 
reimer-3: p=32003 affine_dim=0 affine_vdim=12 hom_dim=1 hom_mult=24 infinity_dim=1 infinity_mult=4 p=1000003 affine_dim=0 affine_vdim=12 hom_dim=1 hom_mult=24 infinity_dim=1 infinity_mult=4 
reimer-4: p=32003 affine_dim=0 affine_vdim=36 hom_dim=2 hom_mult=4 infinity_dim=2 infinity_mult=2 p=1000003 affine_dim=0 affine_vdim=36 hom_dim=2 hom_mult=4 infinity_dim=2 infinity_mult=2 
reimer-5: p=32003 affine_dim=0 affine_vdim=144 hom_dim=2 hom_mult=36 infinity_dim=2 infinity_mult=12 p=1000003 affine_dim=0 affine_vdim=144 hom_dim=2 hom_mult=36 infinity_dim=2 infinity_mult=12 
```

## Cyclic-4

```
LIB "primdec.lib";
ring R = 0, (x1,x2,x3,x4), dp;
ideal I = x1+x2+x3+x4, x1*x2+x2*x3+x3*x4+x4*x1, x1*x2*x3+x2*x3*x4+x3*x4*x1+x4*x1*x2, x1*x2*x3*x4-1;
list P = minAssGTZ(I);
print("components: " + string(size(P)));
int i; for (i = 1; i <= size(P); i++) { print(std(P[i])); print("dim " + string(dim(std(P[i])))); }
ideal Rad = radical(I);
print("radical equal to I: " + string(size(reduce(Rad, std(I))) == 0));
list Q = primdecGTZ(I);
print("primary components: " + string(size(Q)));
for (i = 1; i <= size(Q); i++) { print(std(Q[i][1])); }
quit;
```

```
components: 2
x2+x4,
x1+x3,
x3*x4+1
dim 1
x2+x4,
x1+x3,
x3*x4-1
dim 1
radical equal to I: 0
primary components: 8
x2+x4,
x1+x3,
x3*x4-1
x2+x4,
x1+x3,
x3*x4+1
x4-1,
x3-1,
x1+x2+2,
x2^2+2*x2+1
x4+1,
x3+1,
x1+x2-2,
x2^2-2*x2+1
x3+1,
x2+1,
x1+x4-2,
x4^2-2*x4+1
x3-1,
x2-1,
x1+x4+2,
x4^2+2*x4+1
x2-x3,
x1+x2+x3+x4,
2*x3*x4+x4^2-1,
x3^2+1,
x4^3+2*x2+3*x4
x3-x4,
x1+x2+2*x4,
x4^2+1,
x2^2+2*x2*x4-1
```
