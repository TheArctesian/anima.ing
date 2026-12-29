// The purchase of a subscription with StoreKit (mobile plan M5-10). The shell gives the product and the token of the
// account, and hands what Apple signed to the account; this file decides nothing about the plan and logs nothing.

import StoreKit
import Tauri
import UIKit

private struct ProductArgs: Decodable {
  let product: String
}

private struct BuyArgs: Decodable {
  let product: String
  let token: String
}

private struct FinishArgs: Decodable {
  let id: String
}

private struct PriceReply: Encodable {
  let price: String
  let period: String
}

struct SignedReply: Encodable {
  let id: String
  let transaction: String

  init(_ result: VerificationResult<Transaction>) {
    // The account checks the signature on its server, so an unverified one goes there too and is refused there.
    id = String(result.unsafePayloadValue.id)
    transaction = result.jwsRepresentation
  }
}

private struct ListReply: Encodable {
  let transactions: [SignedReply]
}

private struct BuyReply: Encodable {
  let state: String
  var bought: SignedReply?
}

extension AccountSessionPlugin {
  /// The price in the currency of the person, with the length it is for. `none` when the App Store does not sell it.
  @objc public func productPrice(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ProductArgs.self)
    Task {
      guard let product = try? await Product.products(for: [args.product]).first,
            let period = product.subscription?.subscriptionPeriod, period.value == 1,
            let name = Self.name(of: period.unit)
      else {
        invoke.reject("none")
        return
      }
      invoke.resolve(PriceReply(price: product.displayPrice, period: name))
    }
  }

  @objc public func buyProduct(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(BuyArgs.self)
    guard let token = UUID(uuidString: args.token) else {
      invoke.reject("token")
      return
    }
    Task { @MainActor in
      do {
        guard let product = try await Product.products(for: [args.product]).first else {
          invoke.reject("none")
          return
        }
        switch try await product.purchase(options: [.appAccountToken(token)]) {
        case .success(let result): invoke.resolve(BuyReply(state: "bought", bought: SignedReply(result)))
        case .pending: invoke.resolve(BuyReply(state: "pending"))
        case .userCancelled: invoke.resolve(BuyReply(state: "cancelled"))
        @unknown default: invoke.reject("failed")
        }
      } catch {
        invoke.reject("failed")
      }
    }
  }

  /// What was bought and not yet finished: the account has not taken it.
  @objc public func unfinishedPurchases(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ProductArgs.self)
    Task {
      invoke.resolve(ListReply(transactions: await Self.signed(Transaction.unfinished, of: args.product)))
    }
  }

  /// Asks the App Store again, which can ask the person to sign in, and gives what is paid now.
  @objc public func restorePurchases(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(ProductArgs.self)
    Task {
      do {
        try await AppStore.sync()
      } catch StoreKitError.userCancelled {
        invoke.reject("cancelled")
        return
      } catch {
        invoke.reject("failed")
        return
      }
      invoke.resolve(ListReply(transactions: await Self.signed(Transaction.currentEntitlements, of: args.product)))
    }
  }

  @objc public func finishPurchase(_ invoke: Invoke) throws {
    let args = try invoke.parseArgs(FinishArgs.self)
    Task {
      for await result in Transaction.unfinished where String(result.unsafePayloadValue.id) == args.id {
        await result.unsafePayloadValue.finish()
      }
      invoke.resolve()
    }
  }

  /// The sheet of iOS that changes or cancels a subscription. It answers when the sheet is gone.
  @objc public func manageSubscriptions(_ invoke: Invoke) {
    Task { @MainActor in
      guard let scene = self.manager.viewController?.view.window?.windowScene else {
        invoke.reject("failed")
        return
      }
      do {
        try await AppStore.showManageSubscriptions(in: scene)
        invoke.resolve()
      } catch {
        invoke.reject("failed")
      }
    }
  }

  private static func signed(_ all: Transaction.Transactions, of product: String) async -> [SignedReply] {
    var found: [SignedReply] = []
    for await result in all where result.unsafePayloadValue.productID == product {
      found.append(SignedReply(result))
    }
    return found
  }

  private static func name(of unit: Product.SubscriptionPeriod.Unit) -> String? {
    switch unit {
    case .month: return "month"
    case .year: return "year"
    default: return nil
    }
  }
}
