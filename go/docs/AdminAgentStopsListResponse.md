# AdminAgentStopsListResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Data** | Pointer to [**[]AdminAgentStopsListResponseDataItem**](AdminAgentStopsListResponseDataItem.md) |  | [optional] 
**ResourceType** | Pointer to **string** |  | [optional] 

## Methods

### NewAdminAgentStopsListResponse

`func NewAdminAgentStopsListResponse() *AdminAgentStopsListResponse`

NewAdminAgentStopsListResponse instantiates a new AdminAgentStopsListResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentStopsListResponseWithDefaults

`func NewAdminAgentStopsListResponseWithDefaults() *AdminAgentStopsListResponse`

NewAdminAgentStopsListResponseWithDefaults instantiates a new AdminAgentStopsListResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetData

`func (o *AdminAgentStopsListResponse) GetData() []AdminAgentStopsListResponseDataItem`

GetData returns the Data field if non-nil, zero value otherwise.

### GetDataOk

`func (o *AdminAgentStopsListResponse) GetDataOk() (*[]AdminAgentStopsListResponseDataItem, bool)`

GetDataOk returns a tuple with the Data field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetData

`func (o *AdminAgentStopsListResponse) SetData(v []AdminAgentStopsListResponseDataItem)`

SetData sets Data field to given value.

### HasData

`func (o *AdminAgentStopsListResponse) HasData() bool`

HasData returns a boolean if a field has been set.

### GetResourceType

`func (o *AdminAgentStopsListResponse) GetResourceType() string`

GetResourceType returns the ResourceType field if non-nil, zero value otherwise.

### GetResourceTypeOk

`func (o *AdminAgentStopsListResponse) GetResourceTypeOk() (*string, bool)`

GetResourceTypeOk returns a tuple with the ResourceType field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResourceType

`func (o *AdminAgentStopsListResponse) SetResourceType(v string)`

SetResourceType sets ResourceType field to given value.

### HasResourceType

`func (o *AdminAgentStopsListResponse) HasResourceType() bool`

HasResourceType returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


