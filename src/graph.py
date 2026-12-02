import matplotlib.pyplot as plt
import csv

filename = "./files/report_naive.txt"

bits = []
execution_times = []

with open(filename, "r") as file:
    reader = csv.reader(file)

    next(reader)

    for row in reader:
        bits.append(int(row[0]))
        execution_times.append(float(row[1]))

plt.figure(figsize=(10, 6))

plt.plot(
    bits,
    execution_times,
    marker='o',
    linestyle='-',
    linewidth=2,
    markersize=5,
    label='Tempo médio de execução'
)

plt.title("Tempo De Execução De Ataque vs Tamanho da Chave", fontsize=14)
plt.xlabel("Número de bits", fontsize=12)
plt.ylabel("Tempo médio de execução (nanosegundos)", fontsize=12)

plt.grid(True, linestyle='--', alpha=0.6)

plt.legend()

plt.xticks(bits)

plt.yscale("log")

plt.tight_layout()

plt.savefig("./files/rsa_grafico_naive.png", dpi=300)

plt.show()