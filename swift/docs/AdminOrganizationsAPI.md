# AdminOrganizationsAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminOrgInvitationsCreate**](AdminOrganizationsAPI.md#adminorginvitationscreate) | **POST** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/invitations | Invite a user to an organization
[**adminOrgInvitationsList**](AdminOrganizationsAPI.md#adminorginvitationslist) | **GET** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/invitations | List organization invitations
[**adminOrgInvitationsResend**](AdminOrganizationsAPI.md#adminorginvitationsresend) | **POST** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/invitations/{invId}/resend | Resend an invitation
[**adminOrgInvitationsRevoke**](AdminOrganizationsAPI.md#adminorginvitationsrevoke) | **DELETE** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/invitations/{invId} | Revoke an invitation
[**adminOrgMembersAdd**](AdminOrganizationsAPI.md#adminorgmembersadd) | **POST** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/members | Add a member to an organization
[**adminOrgMembersList**](AdminOrganizationsAPI.md#adminorgmemberslist) | **GET** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/members | List organization members
[**adminOrgMembersRemove**](AdminOrganizationsAPI.md#adminorgmembersremove) | **DELETE** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/members/{userId} | Remove a member from an organization
[**adminOrgRolesCreate**](AdminOrganizationsAPI.md#adminorgrolescreate) | **POST** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/roles | Create an organization role
[**adminOrgRolesDelete**](AdminOrganizationsAPI.md#adminorgrolesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/roles/{roleId} | Delete an organization role
[**adminOrgRolesList**](AdminOrganizationsAPI.md#adminorgroleslist) | **GET** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/roles | List organization roles
[**adminOrganizationsCreate**](AdminOrganizationsAPI.md#adminorganizationscreate) | **POST** /orgs/{orgId}/api/v1/admin/organizations | Create an organization
[**adminOrganizationsDelete**](AdminOrganizationsAPI.md#adminorganizationsdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/organizations/{organizationId} | Delete an organization
[**adminOrganizationsGet**](AdminOrganizationsAPI.md#adminorganizationsget) | **GET** /orgs/{orgId}/api/v1/admin/organizations/{organizationId} | Get an organization
[**adminOrganizationsList**](AdminOrganizationsAPI.md#adminorganizationslist) | **GET** /orgs/{orgId}/api/v1/admin/organizations | List organizations
[**patchAdminOrgMembersUpdate**](AdminOrganizationsAPI.md#patchadminorgmembersupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/members/{userId} | Update a member&#39;s role or status
[**patchAdminOrgRolesUpdate**](AdminOrganizationsAPI.md#patchadminorgrolesupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/roles/{roleId} | Update an organization role
[**patchAdminOrganizationsUpdate**](AdminOrganizationsAPI.md#patchadminorganizationsupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/organizations/{organizationId} | Update an organization
[**putAdminOrgMembersUpdate**](AdminOrganizationsAPI.md#putadminorgmembersupdate) | **PUT** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/members/{userId} | Update a member&#39;s role or status
[**putAdminOrgRolesUpdate**](AdminOrganizationsAPI.md#putadminorgrolesupdate) | **PUT** /orgs/{orgId}/api/v1/admin/organizations/{organizationId}/roles/{roleId} | Update an organization role
[**putAdminOrganizationsUpdate**](AdminOrganizationsAPI.md#putadminorganizationsupdate) | **PUT** /orgs/{orgId}/api/v1/admin/organizations/{organizationId} | Update an organization


# **adminOrgInvitationsCreate**
```swift
    open class func adminOrgInvitationsCreate(orgId: String, organizationId: String, adminOrgInvitationsCreateRequest: AdminOrgInvitationsCreateRequest, completion: @escaping (_ data: AdminOrgInvitationsCreateResponse?, _ error: Error?) -> Void)
```

Invite a user to an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let adminOrgInvitationsCreateRequest = AdminOrgInvitationsCreateRequest(email: "email_example", roleId: 123, message: "message_example", skipEmail: false) // AdminOrgInvitationsCreateRequest | 

// Invite a user to an organization
AdminOrganizationsAPI.adminOrgInvitationsCreate(orgId: orgId, organizationId: organizationId, adminOrgInvitationsCreateRequest: adminOrgInvitationsCreateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **adminOrgInvitationsCreateRequest** | [**AdminOrgInvitationsCreateRequest**](AdminOrgInvitationsCreateRequest.md) |  | 

### Return type

[**AdminOrgInvitationsCreateResponse**](AdminOrgInvitationsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgInvitationsList**
```swift
    open class func adminOrgInvitationsList(orgId: String, organizationId: String, completion: @escaping (_ data: AdminOrgInvitationsListResponse?, _ error: Error?) -> Void)
```

List organization invitations

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 

// List organization invitations
AdminOrganizationsAPI.adminOrgInvitationsList(orgId: orgId, organizationId: organizationId) { (response, error) in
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
 **organizationId** | **String** |  | 

### Return type

[**AdminOrgInvitationsListResponse**](AdminOrgInvitationsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgInvitationsResend**
```swift
    open class func adminOrgInvitationsResend(orgId: String, organizationId: String, invId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Resend an invitation

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let invId = "invId_example" // String | 

// Resend an invitation
AdminOrganizationsAPI.adminOrgInvitationsResend(orgId: orgId, organizationId: organizationId, invId: invId) { (response, error) in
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
 **organizationId** | **String** |  | 
 **invId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgInvitationsRevoke**
```swift
    open class func adminOrgInvitationsRevoke(orgId: String, organizationId: String, invId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Revoke an invitation

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let invId = "invId_example" // String | 

// Revoke an invitation
AdminOrganizationsAPI.adminOrgInvitationsRevoke(orgId: orgId, organizationId: organizationId, invId: invId) { (response, error) in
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
 **organizationId** | **String** |  | 
 **invId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgMembersAdd**
```swift
    open class func adminOrgMembersAdd(orgId: String, organizationId: String, adminOrgMembersAddRequest: AdminOrgMembersAddRequest, completion: @escaping (_ data: AdminOrgMembersAddResponse?, _ error: Error?) -> Void)
```

Add a member to an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let adminOrgMembersAddRequest = AdminOrgMembersAddRequest(userId: 123, roleId: 123) // AdminOrgMembersAddRequest | 

// Add a member to an organization
AdminOrganizationsAPI.adminOrgMembersAdd(orgId: orgId, organizationId: organizationId, adminOrgMembersAddRequest: adminOrgMembersAddRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **adminOrgMembersAddRequest** | [**AdminOrgMembersAddRequest**](AdminOrgMembersAddRequest.md) |  | 

### Return type

[**AdminOrgMembersAddResponse**](AdminOrgMembersAddResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgMembersList**
```swift
    open class func adminOrgMembersList(orgId: String, organizationId: String, page: Int? = nil, limit: Int? = nil, search: String? = nil, status: Status_adminOrgMembersList? = nil, completion: @escaping (_ data: AdminOrgMembersListResponse?, _ error: Error?) -> Void)
```

List organization members

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let page = 987 // Int | Page number. (optional) (default to 1)
let limit = 987 // Int | Members per page (1 to 100). (optional) (default to 25)
let search = "search_example" // String | Members whose email address or name contains this text. (optional)
let status = "status_example" // String | Only members with this status. (optional)

// List organization members
AdminOrganizationsAPI.adminOrgMembersList(orgId: orgId, organizationId: organizationId, page: page, limit: limit, search: search, status: status) { (response, error) in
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
 **organizationId** | **String** |  | 
 **page** | **Int** | Page number. | [optional] [default to 1]
 **limit** | **Int** | Members per page (1 to 100). | [optional] [default to 25]
 **search** | **String** | Members whose email address or name contains this text. | [optional] 
 **status** | **String** | Only members with this status. | [optional] 

### Return type

[**AdminOrgMembersListResponse**](AdminOrgMembersListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgMembersRemove**
```swift
    open class func adminOrgMembersRemove(orgId: String, organizationId: String, userId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Remove a member from an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let userId = "userId_example" // String | 

// Remove a member from an organization
AdminOrganizationsAPI.adminOrgMembersRemove(orgId: orgId, organizationId: organizationId, userId: userId) { (response, error) in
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
 **organizationId** | **String** |  | 
 **userId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgRolesCreate**
```swift
    open class func adminOrgRolesCreate(orgId: String, organizationId: String, adminOrgRolesCreateRequest: AdminOrgRolesCreateRequest, completion: @escaping (_ data: AdminOrgRolesCreateResponse?, _ error: Error?) -> Void)
```

Create an organization role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let adminOrgRolesCreateRequest = AdminOrgRolesCreateRequest(name: "name_example", slug: "slug_example", description: "description_example", isDefault: false) // AdminOrgRolesCreateRequest | 

// Create an organization role
AdminOrganizationsAPI.adminOrgRolesCreate(orgId: orgId, organizationId: organizationId, adminOrgRolesCreateRequest: adminOrgRolesCreateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **adminOrgRolesCreateRequest** | [**AdminOrgRolesCreateRequest**](AdminOrgRolesCreateRequest.md) |  | 

### Return type

[**AdminOrgRolesCreateResponse**](AdminOrgRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgRolesDelete**
```swift
    open class func adminOrgRolesDelete(orgId: String, organizationId: String, roleId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete an organization role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let roleId = "roleId_example" // String | 

// Delete an organization role
AdminOrganizationsAPI.adminOrgRolesDelete(orgId: orgId, organizationId: organizationId, roleId: roleId) { (response, error) in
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
 **organizationId** | **String** |  | 
 **roleId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrgRolesList**
```swift
    open class func adminOrgRolesList(orgId: String, organizationId: String, completion: @escaping (_ data: AdminOrgRolesListResponse?, _ error: Error?) -> Void)
```

List organization roles

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 

// List organization roles
AdminOrganizationsAPI.adminOrgRolesList(orgId: orgId, organizationId: organizationId) { (response, error) in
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
 **organizationId** | **String** |  | 

### Return type

[**AdminOrgRolesListResponse**](AdminOrgRolesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrganizationsCreate**
```swift
    open class func adminOrganizationsCreate(orgId: String, adminOrganizationsCreateRequest: AdminOrganizationsCreateRequest, completion: @escaping (_ data: AdminOrganizationsCreateResponse?, _ error: Error?) -> Void)
```

Create an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminOrganizationsCreateRequest = AdminOrganizationsCreateRequest(name: "name_example", slug: "slug_example", displayName: "displayName_example", description: "description_example", logoUrl: "logoUrl_example", metadata: "TODO", isActive: false) // AdminOrganizationsCreateRequest | 

// Create an organization
AdminOrganizationsAPI.adminOrganizationsCreate(orgId: orgId, adminOrganizationsCreateRequest: adminOrganizationsCreateRequest) { (response, error) in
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
 **adminOrganizationsCreateRequest** | [**AdminOrganizationsCreateRequest**](AdminOrganizationsCreateRequest.md) |  | 

### Return type

[**AdminOrganizationsCreateResponse**](AdminOrganizationsCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrganizationsDelete**
```swift
    open class func adminOrganizationsDelete(orgId: String, organizationId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 

// Delete an organization
AdminOrganizationsAPI.adminOrganizationsDelete(orgId: orgId, organizationId: organizationId) { (response, error) in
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
 **organizationId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrganizationsGet**
```swift
    open class func adminOrganizationsGet(orgId: String, organizationId: String, completion: @escaping (_ data: AdminOrganizationsGetResponse?, _ error: Error?) -> Void)
```

Get an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 

// Get an organization
AdminOrganizationsAPI.adminOrganizationsGet(orgId: orgId, organizationId: organizationId) { (response, error) in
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
 **organizationId** | **String** |  | 

### Return type

[**AdminOrganizationsGetResponse**](AdminOrganizationsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminOrganizationsList**
```swift
    open class func adminOrganizationsList(orgId: String, page: Int? = nil, limit: Int? = nil, search: String? = nil, isActive: Bool? = nil, completion: @escaping (_ data: AdminOrganizationsListResponse?, _ error: Error?) -> Void)
```

List organizations

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let page = 987 // Int | Page number. (optional) (default to 1)
let limit = 987 // Int | Organizations per page (1 to 100). (optional) (default to 25)
let search = "search_example" // String | Organizations whose name or slug contains this text. (optional)
let isActive = true // Bool | Only active (`true`) or inactive (`false`) organizations. (optional)

// List organizations
AdminOrganizationsAPI.adminOrganizationsList(orgId: orgId, page: page, limit: limit, search: search, isActive: isActive) { (response, error) in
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
 **page** | **Int** | Page number. | [optional] [default to 1]
 **limit** | **Int** | Organizations per page (1 to 100). | [optional] [default to 25]
 **search** | **String** | Organizations whose name or slug contains this text. | [optional] 
 **isActive** | **Bool** | Only active (&#x60;true&#x60;) or inactive (&#x60;false&#x60;) organizations. | [optional] 

### Return type

[**AdminOrganizationsListResponse**](AdminOrganizationsListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminOrgMembersUpdate**
```swift
    open class func patchAdminOrgMembersUpdate(orgId: String, organizationId: String, userId: String, putAdminOrgMembersUpdateRequest: PutAdminOrgMembersUpdateRequest, completion: @escaping (_ data: PutAdminOrgMembersUpdateResponse?, _ error: Error?) -> Void)
```

Update a member's role or status

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let userId = "userId_example" // String | 
let putAdminOrgMembersUpdateRequest = PutAdminOrgMembersUpdateRequest(roleId: 123, status: "status_example") // PutAdminOrgMembersUpdateRequest | 

// Update a member's role or status
AdminOrganizationsAPI.patchAdminOrgMembersUpdate(orgId: orgId, organizationId: organizationId, userId: userId, putAdminOrgMembersUpdateRequest: putAdminOrgMembersUpdateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **userId** | **String** |  | 
 **putAdminOrgMembersUpdateRequest** | [**PutAdminOrgMembersUpdateRequest**](PutAdminOrgMembersUpdateRequest.md) |  | 

### Return type

[**PutAdminOrgMembersUpdateResponse**](PutAdminOrgMembersUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminOrgRolesUpdate**
```swift
    open class func patchAdminOrgRolesUpdate(orgId: String, organizationId: String, roleId: String, putAdminOrgRolesUpdateRequest: PutAdminOrgRolesUpdateRequest, completion: @escaping (_ data: AdminOrgRolesCreateResponse?, _ error: Error?) -> Void)
```

Update an organization role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let roleId = "roleId_example" // String | 
let putAdminOrgRolesUpdateRequest = PutAdminOrgRolesUpdateRequest(name: "name_example", description: "description_example") // PutAdminOrgRolesUpdateRequest | 

// Update an organization role
AdminOrganizationsAPI.patchAdminOrgRolesUpdate(orgId: orgId, organizationId: organizationId, roleId: roleId, putAdminOrgRolesUpdateRequest: putAdminOrgRolesUpdateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **roleId** | **String** |  | 
 **putAdminOrgRolesUpdateRequest** | [**PutAdminOrgRolesUpdateRequest**](PutAdminOrgRolesUpdateRequest.md) |  | 

### Return type

[**AdminOrgRolesCreateResponse**](AdminOrgRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminOrganizationsUpdate**
```swift
    open class func patchAdminOrganizationsUpdate(orgId: String, organizationId: String, putAdminOrganizationsUpdateRequest: PutAdminOrganizationsUpdateRequest, completion: @escaping (_ data: AdminOrganizationsGetResponse?, _ error: Error?) -> Void)
```

Update an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let putAdminOrganizationsUpdateRequest = PutAdminOrganizationsUpdateRequest(name: "name_example", slug: "slug_example", displayName: "displayName_example", description: "description_example", logoUrl: "logoUrl_example", metadata: "TODO", isActive: false) // PutAdminOrganizationsUpdateRequest | 

// Update an organization
AdminOrganizationsAPI.patchAdminOrganizationsUpdate(orgId: orgId, organizationId: organizationId, putAdminOrganizationsUpdateRequest: putAdminOrganizationsUpdateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **putAdminOrganizationsUpdateRequest** | [**PutAdminOrganizationsUpdateRequest**](PutAdminOrganizationsUpdateRequest.md) |  | 

### Return type

[**AdminOrganizationsGetResponse**](AdminOrganizationsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminOrgMembersUpdate**
```swift
    open class func putAdminOrgMembersUpdate(orgId: String, organizationId: String, userId: String, putAdminOrgMembersUpdateRequest: PutAdminOrgMembersUpdateRequest, completion: @escaping (_ data: PutAdminOrgMembersUpdateResponse?, _ error: Error?) -> Void)
```

Update a member's role or status

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let userId = "userId_example" // String | 
let putAdminOrgMembersUpdateRequest = PutAdminOrgMembersUpdateRequest(roleId: 123, status: "status_example") // PutAdminOrgMembersUpdateRequest | 

// Update a member's role or status
AdminOrganizationsAPI.putAdminOrgMembersUpdate(orgId: orgId, organizationId: organizationId, userId: userId, putAdminOrgMembersUpdateRequest: putAdminOrgMembersUpdateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **userId** | **String** |  | 
 **putAdminOrgMembersUpdateRequest** | [**PutAdminOrgMembersUpdateRequest**](PutAdminOrgMembersUpdateRequest.md) |  | 

### Return type

[**PutAdminOrgMembersUpdateResponse**](PutAdminOrgMembersUpdateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminOrgRolesUpdate**
```swift
    open class func putAdminOrgRolesUpdate(orgId: String, organizationId: String, roleId: String, putAdminOrgRolesUpdateRequest: PutAdminOrgRolesUpdateRequest, completion: @escaping (_ data: AdminOrgRolesCreateResponse?, _ error: Error?) -> Void)
```

Update an organization role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let roleId = "roleId_example" // String | 
let putAdminOrgRolesUpdateRequest = PutAdminOrgRolesUpdateRequest(name: "name_example", description: "description_example") // PutAdminOrgRolesUpdateRequest | 

// Update an organization role
AdminOrganizationsAPI.putAdminOrgRolesUpdate(orgId: orgId, organizationId: organizationId, roleId: roleId, putAdminOrgRolesUpdateRequest: putAdminOrgRolesUpdateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **roleId** | **String** |  | 
 **putAdminOrgRolesUpdateRequest** | [**PutAdminOrgRolesUpdateRequest**](PutAdminOrgRolesUpdateRequest.md) |  | 

### Return type

[**AdminOrgRolesCreateResponse**](AdminOrgRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminOrganizationsUpdate**
```swift
    open class func putAdminOrganizationsUpdate(orgId: String, organizationId: String, putAdminOrganizationsUpdateRequest: PutAdminOrganizationsUpdateRequest, completion: @escaping (_ data: AdminOrganizationsGetResponse?, _ error: Error?) -> Void)
```

Update an organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let organizationId = "organizationId_example" // String | 
let putAdminOrganizationsUpdateRequest = PutAdminOrganizationsUpdateRequest(name: "name_example", slug: "slug_example", displayName: "displayName_example", description: "description_example", logoUrl: "logoUrl_example", metadata: "TODO", isActive: false) // PutAdminOrganizationsUpdateRequest | 

// Update an organization
AdminOrganizationsAPI.putAdminOrganizationsUpdate(orgId: orgId, organizationId: organizationId, putAdminOrganizationsUpdateRequest: putAdminOrganizationsUpdateRequest) { (response, error) in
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
 **organizationId** | **String** |  | 
 **putAdminOrganizationsUpdateRequest** | [**PutAdminOrganizationsUpdateRequest**](PutAdminOrganizationsUpdateRequest.md) |  | 

### Return type

[**AdminOrganizationsGetResponse**](AdminOrganizationsGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

