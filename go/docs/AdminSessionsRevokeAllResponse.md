# AdminSessionsRevokeAllResponse

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Message** | Pointer to **string** |  | [optional] 
**RevokedSessions** | Pointer to **int32** |  | [optional] 
**SkippedUserCount** | Pointer to **int32** | Users who stay signed in, because they hold a permission that the caller does not hold. | [optional] 
**SkippedUserIds** | Pointer to **[]string** | Ids of these users, at most 100. | [optional] 

## Methods

### NewAdminSessionsRevokeAllResponse

`func NewAdminSessionsRevokeAllResponse() *AdminSessionsRevokeAllResponse`

NewAdminSessionsRevokeAllResponse instantiates a new AdminSessionsRevokeAllResponse object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminSessionsRevokeAllResponseWithDefaults

`func NewAdminSessionsRevokeAllResponseWithDefaults() *AdminSessionsRevokeAllResponse`

NewAdminSessionsRevokeAllResponseWithDefaults instantiates a new AdminSessionsRevokeAllResponse object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetMessage

`func (o *AdminSessionsRevokeAllResponse) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *AdminSessionsRevokeAllResponse) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *AdminSessionsRevokeAllResponse) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *AdminSessionsRevokeAllResponse) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### GetRevokedSessions

`func (o *AdminSessionsRevokeAllResponse) GetRevokedSessions() int32`

GetRevokedSessions returns the RevokedSessions field if non-nil, zero value otherwise.

### GetRevokedSessionsOk

`func (o *AdminSessionsRevokeAllResponse) GetRevokedSessionsOk() (*int32, bool)`

GetRevokedSessionsOk returns a tuple with the RevokedSessions field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRevokedSessions

`func (o *AdminSessionsRevokeAllResponse) SetRevokedSessions(v int32)`

SetRevokedSessions sets RevokedSessions field to given value.

### HasRevokedSessions

`func (o *AdminSessionsRevokeAllResponse) HasRevokedSessions() bool`

HasRevokedSessions returns a boolean if a field has been set.

### GetSkippedUserCount

`func (o *AdminSessionsRevokeAllResponse) GetSkippedUserCount() int32`

GetSkippedUserCount returns the SkippedUserCount field if non-nil, zero value otherwise.

### GetSkippedUserCountOk

`func (o *AdminSessionsRevokeAllResponse) GetSkippedUserCountOk() (*int32, bool)`

GetSkippedUserCountOk returns a tuple with the SkippedUserCount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSkippedUserCount

`func (o *AdminSessionsRevokeAllResponse) SetSkippedUserCount(v int32)`

SetSkippedUserCount sets SkippedUserCount field to given value.

### HasSkippedUserCount

`func (o *AdminSessionsRevokeAllResponse) HasSkippedUserCount() bool`

HasSkippedUserCount returns a boolean if a field has been set.

### GetSkippedUserIds

`func (o *AdminSessionsRevokeAllResponse) GetSkippedUserIds() []string`

GetSkippedUserIds returns the SkippedUserIds field if non-nil, zero value otherwise.

### GetSkippedUserIdsOk

`func (o *AdminSessionsRevokeAllResponse) GetSkippedUserIdsOk() (*[]string, bool)`

GetSkippedUserIdsOk returns a tuple with the SkippedUserIds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSkippedUserIds

`func (o *AdminSessionsRevokeAllResponse) SetSkippedUserIds(v []string)`

SetSkippedUserIds sets SkippedUserIds field to given value.

### HasSkippedUserIds

`func (o *AdminSessionsRevokeAllResponse) HasSkippedUserIds() bool`

HasSkippedUserIds returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


