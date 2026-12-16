# AdminCrossAppAccessAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminCrossAppAccessClientGet**](AdminCrossAppAccessAPI.md#admincrossappaccessclientget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Get the Cross App Access flags of an OAuth client
[**adminCrossAppAccessClientUpdate**](AdminCrossAppAccessAPI.md#admincrossappaccessclientupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/clients/{clientId} | Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
[**adminCrossAppAccessIssuersCreate**](AdminCrossAppAccessAPI.md#admincrossappaccessissuerscreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | Register a trusted issuer of Cross App Access
[**adminCrossAppAccessIssuersDelete**](AdminCrossAppAccessAPI.md#admincrossappaccessissuersdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Remove a trusted issuer of Cross App Access
[**adminCrossAppAccessIssuersGet**](AdminCrossAppAccessAPI.md#admincrossappaccessissuersget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Get a trusted issuer of Cross App Access
[**adminCrossAppAccessIssuersList**](AdminCrossAppAccessAPI.md#admincrossappaccessissuerslist) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers | List the trusted issuers of Cross App Access
[**adminCrossAppAccessIssuersUpdate**](AdminCrossAppAccessAPI.md#admincrossappaccessissuersupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/trusted-issuers/{issuerId} | Update a trusted issuer of Cross App Access (only the fields that are sent change)
[**adminCrossAppAccessPoliciesCreate**](AdminCrossAppAccessAPI.md#admincrossappaccesspoliciescreate) | **POST** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | Create a Cross App Access grant policy
[**adminCrossAppAccessPoliciesDelete**](AdminCrossAppAccessAPI.md#admincrossappaccesspoliciesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Delete a Cross App Access grant policy
[**adminCrossAppAccessPoliciesGet**](AdminCrossAppAccessAPI.md#admincrossappaccesspoliciesget) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Get a Cross App Access grant policy
[**adminCrossAppAccessPoliciesList**](AdminCrossAppAccessAPI.md#admincrossappaccesspolicieslist) | **GET** /orgs/{orgId}/api/v1/admin/cross-app-access/policies | List the Cross App Access grant policies
[**adminCrossAppAccessPoliciesUpdate**](AdminCrossAppAccessAPI.md#admincrossappaccesspoliciesupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/cross-app-access/policies/{policyId} | Update a Cross App Access grant policy (only the fields that are sent change)


# **adminCrossAppAccessClientGet**
```swift
    open class func adminCrossAppAccessClientGet(orgId: String, clientId: String, completion: @escaping (_ data: AdminCrossAppAccessClientGetResponse?, _ error: Error?) -> Void)
```

Get the Cross App Access flags of an OAuth client

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 

// Get the Cross App Access flags of an OAuth client
AdminCrossAppAccessAPI.adminCrossAppAccessClientGet(orgId: orgId, clientId: clientId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **clientId** | **String** |  | 

### Return type

[**AdminCrossAppAccessClientGetResponse**](AdminCrossAppAccessClientGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessClientUpdate**
```swift
    open class func adminCrossAppAccessClientUpdate(orgId: String, clientId: String, crossAppAccessClientWrite: CrossAppAccessClientWrite, completion: @escaping (_ data: AdminCrossAppAccessClientUpdateResponse?, _ error: Error?) -> Void)
```

Set the Cross App Access flags of an OAuth client (only the fields that are sent change)

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let clientId = "clientId_example" // String | 
let crossAppAccessClientWrite = CrossAppAccessClientWrite(crossAppAccessEnabled: false, idJagRedemptionEnabled: false) // CrossAppAccessClientWrite | 

// Set the Cross App Access flags of an OAuth client (only the fields that are sent change)
AdminCrossAppAccessAPI.adminCrossAppAccessClientUpdate(orgId: orgId, clientId: clientId, crossAppAccessClientWrite: crossAppAccessClientWrite) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **clientId** | **String** |  | 
 **crossAppAccessClientWrite** | [**CrossAppAccessClientWrite**](CrossAppAccessClientWrite.md) |  | 

### Return type

[**AdminCrossAppAccessClientUpdateResponse**](AdminCrossAppAccessClientUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersCreate**
```swift
    open class func adminCrossAppAccessIssuersCreate(orgId: String, crossAppAccessIssuerWrite: CrossAppAccessIssuerWrite, completion: @escaping (_ data: AdminCrossAppAccessIssuersCreateResponse?, _ error: Error?) -> Void)
```

Register a trusted issuer of Cross App Access

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let crossAppAccessIssuerWrite = CrossAppAccessIssuerWrite(issuer: "issuer_example", jwksUri: "jwksUri_example", allowedClientId: "allowedClientId_example", allowedRedeemingClientIds: ["allowedRedeemingClientIds_example"], enabled: false) // CrossAppAccessIssuerWrite | 

// Register a trusted issuer of Cross App Access
AdminCrossAppAccessAPI.adminCrossAppAccessIssuersCreate(orgId: orgId, crossAppAccessIssuerWrite: crossAppAccessIssuerWrite) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  | 

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersDelete**
```swift
    open class func adminCrossAppAccessIssuersDelete(orgId: String, issuerId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Remove a trusted issuer of Cross App Access

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let issuerId = "issuerId_example" // String | 

// Remove a trusted issuer of Cross App Access
AdminCrossAppAccessAPI.adminCrossAppAccessIssuersDelete(orgId: orgId, issuerId: issuerId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **issuerId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersGet**
```swift
    open class func adminCrossAppAccessIssuersGet(orgId: String, issuerId: String, completion: @escaping (_ data: AdminCrossAppAccessIssuersGetResponse?, _ error: Error?) -> Void)
```

Get a trusted issuer of Cross App Access

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let issuerId = "issuerId_example" // String | 

// Get a trusted issuer of Cross App Access
AdminCrossAppAccessAPI.adminCrossAppAccessIssuersGet(orgId: orgId, issuerId: issuerId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **issuerId** | **String** |  | 

### Return type

[**AdminCrossAppAccessIssuersGetResponse**](AdminCrossAppAccessIssuersGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersList**
```swift
    open class func adminCrossAppAccessIssuersList(orgId: String, completion: @escaping (_ data: AdminCrossAppAccessIssuersListResponse?, _ error: Error?) -> Void)
```

List the trusted issuers of Cross App Access

The external identity providers whose identity assertions the organization accepts, newest first.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// List the trusted issuers of Cross App Access
AdminCrossAppAccessAPI.adminCrossAppAccessIssuersList(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**AdminCrossAppAccessIssuersListResponse**](AdminCrossAppAccessIssuersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessIssuersUpdate**
```swift
    open class func adminCrossAppAccessIssuersUpdate(orgId: String, issuerId: String, crossAppAccessIssuerWrite: CrossAppAccessIssuerWrite, completion: @escaping (_ data: AdminCrossAppAccessIssuersCreateResponse?, _ error: Error?) -> Void)
```

Update a trusted issuer of Cross App Access (only the fields that are sent change)

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let issuerId = "issuerId_example" // String | 
let crossAppAccessIssuerWrite = CrossAppAccessIssuerWrite(issuer: "issuer_example", jwksUri: "jwksUri_example", allowedClientId: "allowedClientId_example", allowedRedeemingClientIds: ["allowedRedeemingClientIds_example"], enabled: false) // CrossAppAccessIssuerWrite | 

// Update a trusted issuer of Cross App Access (only the fields that are sent change)
AdminCrossAppAccessAPI.adminCrossAppAccessIssuersUpdate(orgId: orgId, issuerId: issuerId, crossAppAccessIssuerWrite: crossAppAccessIssuerWrite) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **issuerId** | **String** |  | 
 **crossAppAccessIssuerWrite** | [**CrossAppAccessIssuerWrite**](CrossAppAccessIssuerWrite.md) |  | 

### Return type

[**AdminCrossAppAccessIssuersCreateResponse**](AdminCrossAppAccessIssuersCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesCreate**
```swift
    open class func adminCrossAppAccessPoliciesCreate(orgId: String, crossAppAccessPolicyWrite: CrossAppAccessPolicyWrite, completion: @escaping (_ data: AdminCrossAppAccessPoliciesCreateResponse?, _ error: Error?) -> Void)
```

Create a Cross App Access grant policy

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let crossAppAccessPolicyWrite = CrossAppAccessPolicyWrite(clientId: "clientId_example", targetAudience: "targetAudience_example", targetClientId: "targetClientId_example", allowedScopes: ["allowedScopes_example"], active: false) // CrossAppAccessPolicyWrite | 

// Create a Cross App Access grant policy
AdminCrossAppAccessAPI.adminCrossAppAccessPoliciesCreate(orgId: orgId, crossAppAccessPolicyWrite: crossAppAccessPolicyWrite) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  | 

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesDelete**
```swift
    open class func adminCrossAppAccessPoliciesDelete(orgId: String, policyId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete a Cross App Access grant policy

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let policyId = "policyId_example" // String | 

// Delete a Cross App Access grant policy
AdminCrossAppAccessAPI.adminCrossAppAccessPoliciesDelete(orgId: orgId, policyId: policyId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **policyId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesGet**
```swift
    open class func adminCrossAppAccessPoliciesGet(orgId: String, policyId: String, completion: @escaping (_ data: AdminCrossAppAccessPoliciesGetResponse?, _ error: Error?) -> Void)
```

Get a Cross App Access grant policy

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let policyId = "policyId_example" // String | 

// Get a Cross App Access grant policy
AdminCrossAppAccessAPI.adminCrossAppAccessPoliciesGet(orgId: orgId, policyId: policyId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **policyId** | **String** |  | 

### Return type

[**AdminCrossAppAccessPoliciesGetResponse**](AdminCrossAppAccessPoliciesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesList**
```swift
    open class func adminCrossAppAccessPoliciesList(orgId: String, completion: @escaping (_ data: AdminCrossAppAccessPoliciesListResponse?, _ error: Error?) -> Void)
```

List the Cross App Access grant policies

Which application may obtain identity assertions for which authorization server, newest first.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 

// List the Cross App Access grant policies
AdminCrossAppAccessAPI.adminCrossAppAccessPoliciesList(orgId: orgId) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 

### Return type

[**AdminCrossAppAccessPoliciesListResponse**](AdminCrossAppAccessPoliciesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminCrossAppAccessPoliciesUpdate**
```swift
    open class func adminCrossAppAccessPoliciesUpdate(orgId: String, policyId: String, crossAppAccessPolicyWrite: CrossAppAccessPolicyWrite, completion: @escaping (_ data: AdminCrossAppAccessPoliciesCreateResponse?, _ error: Error?) -> Void)
```

Update a Cross App Access grant policy (only the fields that are sent change)

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let policyId = "policyId_example" // String | 
let crossAppAccessPolicyWrite = CrossAppAccessPolicyWrite(clientId: "clientId_example", targetAudience: "targetAudience_example", targetClientId: "targetClientId_example", allowedScopes: ["allowedScopes_example"], active: false) // CrossAppAccessPolicyWrite | 

// Update a Cross App Access grant policy (only the fields that are sent change)
AdminCrossAppAccessAPI.adminCrossAppAccessPoliciesUpdate(orgId: orgId, policyId: policyId, crossAppAccessPolicyWrite: crossAppAccessPolicyWrite) { (response, error) in
    guard error == nil else {
        print(error)
        return
    }

    if (response) {
        dump(response)
    }
}
```

### Parameters

Name | Type | Description  | Notes
------------- | ------------- | ------------- | -------------
 **orgId** | **String** |  | 
 **policyId** | **String** |  | 
 **crossAppAccessPolicyWrite** | [**CrossAppAccessPolicyWrite**](CrossAppAccessPolicyWrite.md) |  | 

### Return type

[**AdminCrossAppAccessPoliciesCreateResponse**](AdminCrossAppAccessPoliciesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

