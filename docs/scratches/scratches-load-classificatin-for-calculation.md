Calculate Load Classification for Calculation

```
if destination of circuit is fixture:
    if circuit has more than one load classification:
        return load classification has largest rating
else:
    if circuit contains load classification that is power-fire:
        return power-fire
    else:
        return power-common
```