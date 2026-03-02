# Stories for plasma-source

Inspired by bigboxSWE [video](https://www.youtube.com/watch?v=nqqmwRXSvrw) about finishing a (personal) programming project, I want to implement stories. The aim of this doc is to give us a well-defined and focused **scope**.

# Goals
1. Create a 3D app to display plasma source in fusion reactor
2. Port [openmc-plasma-source](https://github.com/fusion-energy/openmc-plasma-source) to rust version

## Work in Progress
### Engineering stories
- [ ] As an engineer, I want to implement the point source
    - Currently implementing the fuel types calculation as a requriement to build the point source

### Nuclear Physicist stories
- [ ] As a nuclear physicist, I want to understand how to calculate normal distribution in OpenMC
    - Normal distribution used to calculcate Deuterium-Deuterium energy distribution
    - In OpenMC they use `scipy` to calculate the Probabilistic Density Funciton (PDF). I use `statrs` since it is the one available in rust ecosystem
    - For the `numpy` alternative, I use `ndarray`. I can use `ndarray` or `nalgebara` for array ooperations but let's stick to the simplest one.

- [ ] As a nuclear physicist, I want to understand how to calculate tabular distribution in OpenMC
    - Tabular dist/stat required to calculate Tritium-Tritium reaction energy distribution

- [ ] As a nuclear physicist, I want to understand how to calculate discrete distribution in OpenMC

- [ ] As a nuclear physicist, I want to understand how create neutron scattered spectra.
    - We can take an inspiration from the [NeSST](https://github.com/aidancrilly/NeSST) python lib
    
## TODO
### User stories
- [ ] As an user, I want this app to be available in GUI and WebApp
- [ ] As an user, I want to learn and understand how to calculate the plasma source

### Engineering stories
- [ ] As an engineer, I want to implement the ring source
- [ ] As an engineer, I want to implement the tokamak source
- [ ] As an engineer, I want to use egui to build the 3D app so I can create a GUI and webapp with minimal code changes.

### Nuclear Physicist stories
- [ ] As a nuclear physicist, I want to implement required distribution to calculate plasma source
