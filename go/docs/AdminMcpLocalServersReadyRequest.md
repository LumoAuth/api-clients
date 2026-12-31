# AdminMcpLocalServersReadyRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ResourceUri** | **string** | A loopback address: localhost, 127.0.0.1 or [::1]. | 
**Name** | Pointer to **string** | Name of a new server. Ignored when the address is registered already. | [optional] 
**ToolPolicyPresets** | Pointer to **[]string** | Rules of a new server. Without it, tools that only read are open to everyone who can sign in. Ignored when the address is registered already. | [optional] 

## Methods

### NewAdminMcpLocalServersReadyRequest

`func NewAdminMcpLocalServersReadyRequest(resourceUri string, ) *AdminMcpLocalServersReadyRequest`

NewAdminMcpLocalServersReadyRequest instantiates a new AdminMcpLocalServersReadyRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminMcpLocalServersReadyRequestWithDefaults

`func NewAdminMcpLocalServersReadyRequestWithDefaults() *AdminMcpLocalServersReadyRequest`

NewAdminMcpLocalServersReadyRequestWithDefaults instantiates a new AdminMcpLocalServersReadyRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetResourceUri

`func (o *AdminMcpLocalServersReadyRequest) GetResourceUri() string`

GetResourceUri returns the ResourceUri field if non-nil, zero value otherwise.

### GetResourceUriOk

`func (o *AdminMcpLocalServersReadyRequest) GetResourceUriOk() (*string, bool)`

GetResourceUriOk returns a tuple with the ResourceUri field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResourceUri

`func (o *AdminMcpLocalServersReadyRequest) SetResourceUri(v string)`

SetResourceUri sets ResourceUri field to given value.


### GetName

`func (o *AdminMcpLocalServersReadyRequest) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminMcpLocalServersReadyRequest) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminMcpLocalServersReadyRequest) SetName(v string)`

SetName sets Name field to given value.

### HasName

`func (o *AdminMcpLocalServersReadyRequest) HasName() bool`

HasName returns a boolean if a field has been set.

### GetToolPolicyPresets

`func (o *AdminMcpLocalServersReadyRequest) GetToolPolicyPresets() []string`

GetToolPolicyPresets returns the ToolPolicyPresets field if non-nil, zero value otherwise.

### GetToolPolicyPresetsOk

`func (o *AdminMcpLocalServersReadyRequest) GetToolPolicyPresetsOk() (*[]string, bool)`

GetToolPolicyPresetsOk returns a tuple with the ToolPolicyPresets field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetToolPolicyPresets

`func (o *AdminMcpLocalServersReadyRequest) SetToolPolicyPresets(v []string)`

SetToolPolicyPresets sets ToolPolicyPresets field to given value.

### HasToolPolicyPresets

`func (o *AdminMcpLocalServersReadyRequest) HasToolPolicyPresets() bool`

HasToolPolicyPresets returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


