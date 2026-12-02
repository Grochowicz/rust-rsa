import matplotlib.pyplot as plt
import csv


def read_data(filename):
    bits = []
    times = []

    with open(filename, "r") as file:
        reader = csv.reader(file)
        next(reader)
        for row in reader:
            bits.append(int(row[0]))
            times.append(float(row[1]))

    return bits, times



naive_bits, naive_times = read_data("./files/report_naive.txt")

rho_bits, rho_times = read_data("./files/report_rho.txt")


plt.figure(figsize=(12, 7))


plt.plot(
    naive_bits,
    naive_times,
    marker='o',
    linestyle='-',
    linewidth=2,
    markersize=5,
    label='Naive'
)

plt.plot(
    rho_bits,
    rho_times,
    marker='s',
    linestyle='-',
    linewidth=2,
    markersize=5,
    label="Pollard's Rho"
)

plt.title(
    "Fatoração RSA: Naive vs Pollard's Rho",
    fontsize=14
)

plt.xlabel("Número de bits", fontsize=12)
plt.ylabel("Tempo médio de execução (nanosegundos)", fontsize=12)

plt.grid(True, linestyle='--', alpha=0.6)
plt.legend(fontsize=11)

plt.yscale("log")

plt.tight_layout()

plt.savefig("./files/rsa_comparacao.png", dpi=300)

plt.show()