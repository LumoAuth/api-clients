# AdminRolesAPI

All URIs are relative to *https://app.lumoauth.dev*

Method | HTTP request | Description
------------- | ------------- | -------------
[**adminRolesAddPermissions**](AdminRolesAPI.md#adminrolesaddpermissions) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Add permission(s) to a role
[**adminRolesAddUser**](AdminRolesAPI.md#adminrolesadduser) | **POST** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Assign a user to a role
[**adminRolesCreate**](AdminRolesAPI.md#adminrolescreate) | **POST** /orgs/{orgId}/api/v1/admin/roles | Create a new role
[**adminRolesDelete**](AdminRolesAPI.md#adminrolesdelete) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Delete a role
[**adminRolesGet**](AdminRolesAPI.md#adminrolesget) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Get a single role by ID or slug
[**adminRolesGetPermissions**](AdminRolesAPI.md#adminrolesgetpermissions) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Get role permissions
[**adminRolesGetUsers**](AdminRolesAPI.md#adminrolesgetusers) | **GET** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users | Get users assigned to a role
[**adminRolesList**](AdminRolesAPI.md#adminroleslist) | **GET** /orgs/{orgId}/api/v1/admin/roles | List all roles in the organization
[**adminRolesRemovePermission**](AdminRolesAPI.md#adminrolesremovepermission) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions/{permissionId} | Remove a permission from a role
[**adminRolesRemoveUser**](AdminRolesAPI.md#adminrolesremoveuser) | **DELETE** /orgs/{orgId}/api/v1/admin/roles/{roleId}/users/{userId} | Remove a user from a role
[**adminRolesUpdatePermissions**](AdminRolesAPI.md#adminrolesupdatepermissions) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId}/permissions | Update role permissions (replaces all)
[**patchAdminRolesUpdate**](AdminRolesAPI.md#patchadminrolesupdate) | **PATCH** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role
[**putAdminRolesUpdate**](AdminRolesAPI.md#putadminrolesupdate) | **PUT** /orgs/{orgId}/api/v1/admin/roles/{roleId} | Update an existing role


# **adminRolesAddPermissions**
```swift
    open class func adminRolesAddPermissions(orgId: String, roleId: String, adminRolesAddPermissionsRequest: AdminRolesAddPermissionsRequest, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Add permission(s) to a role

Needs `roles.assign-permissions` and `roles.edit`. Takes `permissionId` or a list `permissionIds`. Every id is judged before anything changes: an unknown id is 400 (`Unknown permission: <id>`), and a built-in permission that the caller does not hold is 403 (the organization's own permissions need nothing more). Either refusal adds nothing. A permission that the role already holds is left as it is. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole request with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let adminRolesAddPermissionsRequest = AdminRolesAddPermissionsRequest(permissionId: 123, permissionIds: [123]) // AdminRolesAddPermissionsRequest | 

// Add permission(s) to a role
AdminRolesAPI.adminRolesAddPermissions(orgId: orgId, roleId: roleId, adminRolesAddPermissionsRequest: adminRolesAddPermissionsRequest) { (response, error) in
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
 **roleId** | **String** |  | 
 **adminRolesAddPermissionsRequest** | [**AdminRolesAddPermissionsRequest**](AdminRolesAddPermissionsRequest.md) |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesAddUser**
```swift
    open class func adminRolesAddUser(orgId: String, roleId: String, adminRolesAddUserRequest: AdminRolesAddUserRequest, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Assign a user to a role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let adminRolesAddUserRequest = AdminRolesAddUserRequest(userId: 123) // AdminRolesAddUserRequest | 

// Assign a user to a role
AdminRolesAPI.adminRolesAddUser(orgId: orgId, roleId: roleId, adminRolesAddUserRequest: adminRolesAddUserRequest) { (response, error) in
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
 **roleId** | **String** |  | 
 **adminRolesAddUserRequest** | [**AdminRolesAddUserRequest**](AdminRolesAddUserRequest.md) |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesCreate**
```swift
    open class func adminRolesCreate(orgId: String, adminRolesCreateRequest: AdminRolesCreateRequest, completion: @escaping (_ data: AdminRolesCreateResponse?, _ error: Error?) -> Void)
```

Create a new role

Optional `permissions` is a list of permission slugs. Giving it needs `roles.assign-permissions` as well as `roles.create`, and every built-in permission must be one that the caller holds (the organization's own permissions need nothing more); otherwise the answer is 403 and no role is created. An unknown slug is 400.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let adminRolesCreateRequest = AdminRolesCreateRequest(name: "name_example", slug: "slug_example", description: "description_example", permissions: ["permissions_example"]) // AdminRolesCreateRequest | 

// Create a new role
AdminRolesAPI.adminRolesCreate(orgId: orgId, adminRolesCreateRequest: adminRolesCreateRequest) { (response, error) in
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
 **adminRolesCreateRequest** | [**AdminRolesCreateRequest**](AdminRolesCreateRequest.md) |  | 

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesDelete**
```swift
    open class func adminRolesDelete(orgId: String, roleId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Delete a role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 

// Delete a role
AdminRolesAPI.adminRolesDelete(orgId: orgId, roleId: roleId) { (response, error) in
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
 **roleId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesGet**
```swift
    open class func adminRolesGet(orgId: String, roleId: String, completion: @escaping (_ data: AdminRolesGetResponse?, _ error: Error?) -> Void)
```

Get a single role by ID or slug

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 

// Get a single role by ID or slug
AdminRolesAPI.adminRolesGet(orgId: orgId, roleId: roleId) { (response, error) in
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
 **roleId** | **String** |  | 

### Return type

[**AdminRolesGetResponse**](AdminRolesGetResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesGetPermissions**
```swift
    open class func adminRolesGetPermissions(orgId: String, roleId: String, completion: @escaping (_ data: AdminRolesGetPermissionsResponse?, _ error: Error?) -> Void)
```

Get role permissions

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 

// Get role permissions
AdminRolesAPI.adminRolesGetPermissions(orgId: orgId, roleId: roleId) { (response, error) in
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
 **roleId** | **String** |  | 

### Return type

[**AdminRolesGetPermissionsResponse**](AdminRolesGetPermissionsResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesGetUsers**
```swift
    open class func adminRolesGetUsers(orgId: String, roleId: String, page: Int? = nil, limit: Int? = nil, completion: @escaping (_ data: AdminRolesGetUsersResponse?, _ error: Error?) -> Void)
```

Get users assigned to a role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let page = 987 // Int | Page number. (optional) (default to 1)
let limit = 987 // Int | Users per page (1 to 100). (optional) (default to 25)

// Get users assigned to a role
AdminRolesAPI.adminRolesGetUsers(orgId: orgId, roleId: roleId, page: page, limit: limit) { (response, error) in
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
 **roleId** | **String** |  | 
 **page** | **Int** | Page number. | [optional] [default to 1]
 **limit** | **Int** | Users per page (1 to 100). | [optional] [default to 25]

### Return type

[**AdminRolesGetUsersResponse**](AdminRolesGetUsersResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesList**
```swift
    open class func adminRolesList(orgId: String, page: Int? = nil, limit: Int? = nil, search: String? = nil, isSystem: Bool? = nil, sortBy: SortBy_adminRolesList? = nil, sortDir: SortDir_adminRolesList? = nil, completion: @escaping (_ data: AdminRolesListResponse?, _ error: Error?) -> Void)
```

List all roles in the organization

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let page = 987 // Int | Page number. (optional) (default to 1)
let limit = 987 // Int | Roles per page (1 to 100). (optional) (default to 25)
let search = "search_example" // String | Roles whose name or slug contains this text (case-sensitive). (optional)
let isSystem = true // Bool | Only system roles (`true`) or only roles of the organization (`false`). (optional)
let sortBy = "sortBy_example" // String | Sort field. (optional) (default to .name)
let sortDir = "sortDir_example" // String | Sort direction. (optional) (default to .asc)

// List all roles in the organization
AdminRolesAPI.adminRolesList(orgId: orgId, page: page, limit: limit, search: search, isSystem: isSystem, sortBy: sortBy, sortDir: sortDir) { (response, error) in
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
 **limit** | **Int** | Roles per page (1 to 100). | [optional] [default to 25]
 **search** | **String** | Roles whose name or slug contains this text (case-sensitive). | [optional] 
 **isSystem** | **Bool** | Only system roles (&#x60;true&#x60;) or only roles of the organization (&#x60;false&#x60;). | [optional] 
 **sortBy** | **String** | Sort field. | [optional] [default to .name]
 **sortDir** | **String** | Sort direction. | [optional] [default to .asc]

### Return type

[**AdminRolesListResponse**](AdminRolesListResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesRemovePermission**
```swift
    open class func adminRolesRemovePermission(orgId: String, roleId: String, permissionId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Remove a permission from a role

Needs `roles.assign-permissions` and `roles.edit`.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let permissionId = "permissionId_example" // String | 

// Remove a permission from a role
AdminRolesAPI.adminRolesRemovePermission(orgId: orgId, roleId: roleId, permissionId: permissionId) { (response, error) in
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
 **roleId** | **String** |  | 
 **permissionId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesRemoveUser**
```swift
    open class func adminRolesRemoveUser(orgId: String, roleId: String, userId: String, completion: @escaping (_ data: MessageResponse?, _ error: Error?) -> Void)
```

Remove a user from a role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let userId = "userId_example" // String | 

// Remove a user from a role
AdminRolesAPI.adminRolesRemoveUser(orgId: orgId, roleId: roleId, userId: userId) { (response, error) in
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
 **roleId** | **String** |  | 
 **userId** | **String** |  | 

### Return type

[**MessageResponse**](MessageResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: Not defined
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **adminRolesUpdatePermissions**
```swift
    open class func adminRolesUpdatePermissions(orgId: String, roleId: String, adminRolesUpdatePermissionsRequest: AdminRolesUpdatePermissionsRequest, completion: @escaping (_ data: AdminRolesCreateResponse?, _ error: Error?) -> Void)
```

Update role permissions (replaces all)

Needs `roles.assign-permissions` and `roles.edit`. `permissions` is the full list of permission slugs that the role should grant. The whole list is judged before anything changes: an unknown slug is 400 (`Unknown permission: <slug>`), and a built-in permission that the role does not hold yet must be one that the caller holds, otherwise 403. The organization's own permissions need nothing more. Either refusal changes nothing. Built-in permissions on the role that the caller does not hold are kept, whether or not the list names them. When the role starts to open the admin portal, each active holder that is not an administrator yet takes an admin seat; too few free seats refuse the whole change with 403 `plan_limit_reached`, and `requested` says how many seats it needs.

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let adminRolesUpdatePermissionsRequest = AdminRolesUpdatePermissionsRequest(permissions: ["permissions_example"]) // AdminRolesUpdatePermissionsRequest | 

// Update role permissions (replaces all)
AdminRolesAPI.adminRolesUpdatePermissions(orgId: orgId, roleId: roleId, adminRolesUpdatePermissionsRequest: adminRolesUpdatePermissionsRequest) { (response, error) in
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
 **roleId** | **String** |  | 
 **adminRolesUpdatePermissionsRequest** | [**AdminRolesUpdatePermissionsRequest**](AdminRolesUpdatePermissionsRequest.md) |  | 

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **patchAdminRolesUpdate**
```swift
    open class func patchAdminRolesUpdate(orgId: String, roleId: String, putAdminOrgRolesUpdateRequest: PutAdminOrgRolesUpdateRequest, completion: @escaping (_ data: AdminRolesCreateResponse?, _ error: Error?) -> Void)
```

Update an existing role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let putAdminOrgRolesUpdateRequest = PutAdminOrgRolesUpdateRequest(name: "name_example", description: "description_example") // PutAdminOrgRolesUpdateRequest | 

// Update an existing role
AdminRolesAPI.patchAdminRolesUpdate(orgId: orgId, roleId: roleId, putAdminOrgRolesUpdateRequest: putAdminOrgRolesUpdateRequest) { (response, error) in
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
 **roleId** | **String** |  | 
 **putAdminOrgRolesUpdateRequest** | [**PutAdminOrgRolesUpdateRequest**](PutAdminOrgRolesUpdateRequest.md) |  | 

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

# **putAdminRolesUpdate**
```swift
    open class func putAdminRolesUpdate(orgId: String, roleId: String, putAdminOrgRolesUpdateRequest: PutAdminOrgRolesUpdateRequest, completion: @escaping (_ data: AdminRolesCreateResponse?, _ error: Error?) -> Void)
```

Update an existing role

### Example
```swift
// The following code samples are still beta. For any issue, please report via http://github.com/OpenAPITools/openapi-generator/issues/new
import LumoAuthAPIClient

let orgId = "orgId_example" // String | 
let roleId = "roleId_example" // String | 
let putAdminOrgRolesUpdateRequest = PutAdminOrgRolesUpdateRequest(name: "name_example", description: "description_example") // PutAdminOrgRolesUpdateRequest | 

// Update an existing role
AdminRolesAPI.putAdminRolesUpdate(orgId: orgId, roleId: roleId, putAdminOrgRolesUpdateRequest: putAdminOrgRolesUpdateRequest) { (response, error) in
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
 **roleId** | **String** |  | 
 **putAdminOrgRolesUpdateRequest** | [**PutAdminOrgRolesUpdateRequest**](PutAdminOrgRolesUpdateRequest.md) |  | 

### Return type

[**AdminRolesCreateResponse**](AdminRolesCreateResponse.md)

### Authorization

[ApiKeyAuth](../README.md#ApiKeyAuth), [BearerAuth](../README.md#BearerAuth)

### HTTP request headers

 - **Content-Type**: application/json
 - **Accept**: application/json

[[Back to top]](#) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to Model list]](../README.md#documentation-for-models) [[Back to README]](../README.md)

