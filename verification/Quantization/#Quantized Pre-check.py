#Quantized Pre-check

import numpy as np

def make_random_vector(n=1000, mode = "mixed",rng=None):

    if rng is None:
        rng = np.random.default_rng()

    if mode== "uniform":
        v=rng.uniform(-3,3,n)
    elif mode == "exponential":
        v= rng.exponential(1,n)
    elif mode == "normal":
        v= rng.normal (0,1,n)
    elif mode == "mixed": #mixed distributions
        modes = rng.choice([0, 1, 2], size=n)
        v = np.empty(n)
        v[modes == 0] = rng.normal(0, 1, np.sum(modes == 0))      
        v[modes == 1] = rng.uniform(-3, 3, np.sum(modes == 1))     
        v[modes == 2] = rng.exponential(1, np.sum(modes == 2))     
    else: 
        raise ValueError("Mode must be 'uniform', 'exponential','normal, or 'mixed' ' ")
    return v


#quant check
def quant_check(v, beta=0.005, levels=256, sqnr_db_min=20.0, chi2_per_dof_max =1.5):
    v = np.asarray(v, dtype=np.float64)
    mu = float(np.mean(v))
    var = float(np.var(v))
    std = np.sqrt(var)

    # percentile for clipping range
    xmin = float(np.percentile(v, 100*beta))
    xmax = float(np.percentile(v, 100*(1.0 - beta)))
    step = (xmax - xmin) / (levels - 1)
    if step <= 0: ##Step size
        return dict(pass_check=False, reason="Negative step")

    # zero point (midpoint for symmetry)
    Z = (levels - 1) / 2

    # clipping rate
    clipped = np.sum((v < xmin) | (v > xmax))
    clip_rate = clipped / v.size 


    #Chi square Test to check bin size
    counts,_ = np.histogram(v,bins=levels,range=(xmin,xmax))
    E  = v.size / levels

    chi2 = np.sum((counts - E)**2 /E) if E>0 else np.inf
    chi2_per_dof = chi2/(levels-1)


    # SQNR and R checks
    mse = (step ** 2) / 12.0
    sqnr = var / mse
    sqnr_db = 10 * np.log10(sqnr)

    pass_clip = clip_rate <= 0.01
    pass_sqnr = sqnr_db >= sqnr_db_min
    pass_bins = chi2_per_dof <=chi2_per_dof_max
    pass_check = pass_clip and pass_sqnr and pass_bins 

    return dict(
        pass_check=pass_check,
        mean=mu,
        var=var,
        std=std,
        xmin=xmin,
        xmax=xmax,
        step=step,
        Z=Z,
        clip_rate=clip_rate,
        sqnr_db=sqnr_db
    )

# Test
rng = np.random.default_rng(42)
v_uniform = make_random_vector(5000, mode="uniform", rng=rng)
v_normal = make_random_vector(5000, mode = "normal", rng=rng)
v_exponential = make_random_vector(5000,"exponential", rng=rng)
v_mixed = make_random_vector(5000, mode= "mixed", rng=rng)


report_uniform = quant_check(v_uniform)
report_normal = quant_check(v_normal)
report_exponential = quant_check(v_exponential)
report_mixed = quant_check(v_mixed)


print("Uniform Distributed vector: ")
for k, val in report_uniform.items():
    print(f"{k:15s}: {val}")


print("Normal Distributed vector: ")
for k, val in report_normal.items():
    print(f"{k:15s}: {val}")


print("Exponentially Distributed vector: ")
for k, val in report_exponential.items():
    print(f"{k:15s}: {val}")

print("Mixed Distributed vector: ")
for k, val in report_mixed.items():
    print(f"{k:15s}: {val}")
