// swift-tools-version: 6.2
import PackageDescription

let package = Package(
    name: "cohere-coreml-helper",
    platforms: [.macOS(.v14)],
    products: [
        .executable(name: "cohere-coreml-helper", targets: ["cohere-coreml-helper"])
    ],
    dependencies: [
        .package(
            url: "https://github.com/FluidInference/FluidAudio.git",
            // v0.18.8
            revision: "7e73ea3099706a21cf06e478c4440d1e9cdd0830",
            traits: []
        )
    ],
    targets: [
        .target(name: "CohereWorkerCore"),
        .executableTarget(
            name: "cohere-coreml-helper",
            dependencies: [
                .product(name: "FluidAudio", package: "FluidAudio"),
                "CohereWorkerCore"
            ]
        ),
        .testTarget(
            name: "CohereWorkerCoreTests",
            dependencies: ["CohereWorkerCore"]
        )
    ],
    swiftLanguageModes: [.v5]
)
